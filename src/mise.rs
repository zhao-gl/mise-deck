use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::thread;
use std::time::{Duration, Instant};

use chrono::{Datelike, Local};
use serde_json::Value;
use wait_timeout::ChildExt;

pub const MAX_REMOTE_VERSIONS: usize = 60;

// ---------------------------------------------------------------------------
// Data model
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct ToolVersion {
    pub tool: String,
    pub version: String,
    pub requested: Option<String>,
    pub install_path: Option<String>,
    pub source: Option<String>,
    pub installed: bool,
    pub active: bool,
    pub size_bytes: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Outdated {
    pub tool: String,
    pub current: String,
    pub latest: String,
}

#[derive(Clone, Debug, Default)]
pub struct ToolGroup {
    pub name: String,
    pub versions: Vec<ToolVersion>,
    pub installed_count: usize,
    pub active_version: Option<String>,
    pub total_bytes: u64,
    pub latest_installed: Option<String>,
    pub source: Option<String>,
}

impl ToolGroup {
    pub fn has_installed(&self, version: &str) -> bool {
        self.versions
            .iter()
            .any(|v| v.version == version && v.installed)
    }
}

#[derive(Clone, Debug, Default)]
pub struct ConfigFileInfo {
    pub path: String,
    pub tools: Vec<String>,
    pub is_global: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub checked_at: String,
    pub mise_version: String,
    pub tools: Vec<ToolGroup>,
    pub outdated: Vec<Outdated>,
    pub outdated_error: Option<String>,
    pub config_path: Option<String>,
    pub config_text: String,
    pub config_files: Vec<ConfigFileInfo>,
    pub settings: Vec<(String, String)>,
    pub doctor_output: String,
    pub doctor_ok: bool,
    pub doctor_info: BTreeMap<String, String>,
}

impl Snapshot {
    pub fn group(&self, name: &str) -> Option<&ToolGroup> {
        self.tools.iter().find(|g| g.name == name)
    }

    pub fn installed_tool_count(&self) -> usize {
        self.tools.iter().filter(|g| g.installed_count > 0).count()
    }

    pub fn installed_version_count(&self) -> usize {
        self.tools.iter().map(|g| g.installed_count).sum()
    }

    pub fn active_tools(&self) -> Vec<&ToolGroup> {
        let mut active: Vec<&ToolGroup> = self
            .tools
            .iter()
            .filter(|g| g.active_version.is_some())
            .collect();
        active.sort_by(|a, b| a.name.cmp(&b.name));
        active
    }

    pub fn active_tool_count(&self) -> usize {
        self.tools
            .iter()
            .filter(|g| g.active_version.is_some())
            .count()
    }

    pub fn total_bytes(&self) -> u64 {
        self.tools.iter().map(|g| g.total_bytes).sum()
    }

    pub fn outdated_for(&self, tool: &str) -> Option<&Outdated> {
        self.outdated.iter().find(|o| o.tool == tool)
    }
}

#[derive(Clone, Debug, Default)]
pub struct RegistryEntry {
    pub name: String,
    pub backends: Vec<String>,
}

impl RegistryEntry {
    pub fn backend_label(&self) -> String {
        self.backends
            .first()
            .cloned()
            .unwrap_or_else(|| "unknown".to_string())
    }
}

#[derive(Clone, Debug)]
pub struct RemoteVersions {
    pub tool: String,
    pub versions: Vec<String>,
    pub total: usize,
}

#[derive(Clone, Debug, Default)]
pub struct DoctorIssue {
    pub title: String,
    pub detail: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct DoctorReport {
    pub problems: Vec<DoctorIssue>,
    pub warnings: Vec<DoctorIssue>,
}

#[derive(Clone, Debug)]
pub struct CmdOutput {
    pub ok: bool,
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl CmdOutput {
    pub fn error_tail(&self) -> String {
        let raw = if self.stderr.trim().is_empty() {
            &self.stdout
        } else {
            &self.stderr
        };
        let cleaned = strip_ansi(raw);
        let text = cleaned.trim();
        if text.is_empty() {
            return match self.code {
                Some(code) => {
                    format!("mise 没有返回错误详情，可能被中断或网络异常（状态码 {code}）")
                }
                None => "命令执行失败".to_string(),
            };
        }
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        let start = lines.len().saturating_sub(8);
        let joined = lines[start..].join("\n");
        truncate_chars(&joined, 700)
    }
}

#[derive(Clone, Debug)]
pub struct OpOutcome {
    pub ok: bool,
    pub title: String,
    pub detail: String,
}

pub fn now_clock() -> String {
    Local::now().format("%H:%M:%S").to_string()
}

pub fn greeting_date() -> String {
    let now = Local::now();
    let weekdays = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];
    let weekday = weekdays[now.weekday().num_days_from_monday() as usize];
    format!("{}月{}日 · {}", now.month(), now.day(), weekday)
}

// ---------------------------------------------------------------------------
// Command execution
// ---------------------------------------------------------------------------

pub fn mise_bin() -> String {
    std::env::var("MISE_BIN").unwrap_or_else(|_| "mise".to_string())
}

/// Cancellation is only consulted by explicitly cancellable steps (installs
/// and upgrades), so a stale request can never abort snapshot/registry reads.
static CANCEL_REQUESTED: AtomicBool = AtomicBool::new(false);
const CANCELLED_MARKER: &str = "__mise_deck_cancelled__";
pub const CANCELLED_DETAIL: &str = "已取消";

pub fn request_cancel() {
    CANCEL_REQUESTED.store(true, AtomicOrdering::SeqCst);
}

pub fn clear_cancel() {
    CANCEL_REQUESTED.store(false, AtomicOrdering::SeqCst);
}

fn kill_child_tree(child: &mut std::process::Child) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let pid = child.id().to_string();
        let _ = Command::new("taskkill")
            .args(["/PID", pid.as_str(), "/T", "/F"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(0x0800_0000)
            .status();
    }
    let _ = child.kill();
}

/// Run a mise subcommand, draining stdout/stderr on helper threads so a verbose
/// child can never block on a full pipe buffer while we wait for it.
pub fn run_mise(args: &[&str], timeout: Option<Duration>) -> Result<CmdOutput, String> {
    run_mise_inner(args, timeout, false)
}

fn run_mise_inner(
    args: &[&str],
    timeout: Option<Duration>,
    cancellable: bool,
) -> Result<CmdOutput, String> {
    let mut cmd = Command::new(mise_bin());
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("NO_COLOR", "1")
        .env("CLICOLOR", "0")
        .env("MISE_COLOR", "false");

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: never flash a console window from this GUI app.
        cmd.creation_flags(0x0800_0000);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("无法启动 mise（{}）：{e}", mise_bin()))?;

    let mut stdout_pipe = child
        .stdout
        .take()
        .ok_or_else(|| "无法读取 mise 输出".to_string())?;
    let mut stderr_pipe = child
        .stderr
        .take()
        .ok_or_else(|| "无法读取 mise 错误输出".to_string())?;

    let out_thread = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout_pipe.read_to_end(&mut buf);
        buf
    });
    let err_thread = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stderr_pipe.read_to_end(&mut buf);
        buf
    });

    let status = if cancellable {
        let deadline = timeout.map(|duration| Instant::now() + duration);
        loop {
            if CANCEL_REQUESTED.load(AtomicOrdering::SeqCst) {
                kill_child_tree(&mut child);
                let _ = child.wait();
                let _ = out_thread.join();
                let _ = err_thread.join();
                return Err(CANCELLED_MARKER.to_string());
            }
            let slice = match deadline {
                Some(deadline) => {
                    let now = Instant::now();
                    if now >= deadline {
                        kill_child_tree(&mut child);
                        let _ = child.wait();
                        let _ = out_thread.join();
                        let _ = err_thread.join();
                        return Err(format!(
                            "命令超时（{} 秒）",
                            timeout.map(|d| d.as_secs()).unwrap_or_default()
                        ));
                    }
                    (deadline - now).min(Duration::from_millis(80))
                }
                None => Duration::from_millis(80),
            };
            match child
                .wait_timeout(slice)
                .map_err(|e| format!("等待 mise 结束失败：{e}"))?
            {
                Some(status) => break status,
                None => continue,
            }
        }
    } else {
        match timeout {
            None => child
                .wait()
                .map_err(|e| format!("等待 mise 结束失败：{e}"))?,
            Some(duration) => match child
                .wait_timeout(duration)
                .map_err(|e| format!("等待 mise 结束失败：{e}"))?
            {
                Some(status) => status,
                None => {
                    kill_child_tree(&mut child);
                    let _ = child.wait();
                    let _ = out_thread.join();
                    let _ = err_thread.join();
                    return Err(format!("命令超时（{} 秒）", duration.as_secs()));
                }
            },
        }
    };

    let stdout = String::from_utf8_lossy(&out_thread.join().unwrap_or_default()).into_owned();
    let stderr = String::from_utf8_lossy(&err_thread.join().unwrap_or_default()).into_owned();

    Ok(CmdOutput {
        ok: status.success(),
        code: status.code(),
        stdout,
        stderr,
    })
}

// ---------------------------------------------------------------------------
// Parsers
// ---------------------------------------------------------------------------

pub fn parse_ls_json(raw: &str) -> Result<Vec<ToolVersion>, String> {
    let root: Value = serde_json::from_str(raw).map_err(|e| format!("解析工具列表失败：{e}"))?;
    let obj = root
        .as_object()
        .ok_or_else(|| "工具列表格式不是 JSON 对象".to_string())?;

    let mut versions = Vec::new();
    for (tool, entries) in obj {
        let Some(list) = entries.as_array() else {
            continue;
        };
        for item in list {
            let Some(version) = item.get("version").and_then(Value::as_str) else {
                continue;
            };
            let requested = item
                .get("requested_version")
                .and_then(Value::as_str)
                .map(str::to_string);
            let install_path = item
                .get("install_path")
                .and_then(Value::as_str)
                .map(str::to_string);
            let source = item
                .get("source")
                .and_then(|s| s.get("path"))
                .and_then(Value::as_str)
                .map(str::to_string);
            let installed = item
                .get("installed")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            let active = item.get("active").and_then(Value::as_bool).unwrap_or(false);

            versions.push(ToolVersion {
                tool: tool.clone(),
                version: version.to_string(),
                requested,
                install_path,
                source,
                installed,
                active,
                size_bytes: 0,
            });
        }
    }
    Ok(versions)
}

pub fn group_tools(mut versions: Vec<ToolVersion>) -> Vec<ToolGroup> {
    let mut map: BTreeMap<String, Vec<ToolVersion>> = BTreeMap::new();
    for version in versions.drain(..) {
        map.entry(version.tool.clone()).or_default().push(version);
    }

    let mut groups: Vec<ToolGroup> = map
        .into_iter()
        .map(|(name, mut list)| {
            list.sort_by(|a, b| compare_versions(&b.version, &a.version));
            let installed: Vec<&ToolVersion> = list.iter().filter(|v| v.installed).collect();
            let installed_count = installed.len();
            let active = list
                .iter()
                .find(|v| v.active)
                .map(|v| (v.version.clone(), v.source.clone()));
            let total_bytes = installed.iter().map(|v| v.size_bytes).sum();
            let latest_installed = installed.first().map(|v| v.version.clone());
            let source = active
                .as_ref()
                .and_then(|(_, source)| source.clone())
                .or_else(|| list.iter().find_map(|v| v.source.clone()));
            ToolGroup {
                name,
                versions: list,
                installed_count,
                active_version: active.map(|(version, _)| version),
                total_bytes,
                latest_installed,
                source,
            }
        })
        .collect();

    // Active tools first, then alphabetical.
    groups.sort_by(
        |a, b| match (a.active_version.is_some(), b.active_version.is_some()) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            _ => a.name.cmp(&b.name),
        },
    );
    groups
}

pub fn parse_outdated_json(raw: &str) -> Result<Vec<Outdated>, String> {
    let root: Value = serde_json::from_str(raw).map_err(|e| format!("解析更新信息失败：{e}"))?;
    let Some(obj) = root.as_object() else {
        return Ok(Vec::new());
    };
    let mut list = Vec::new();
    for (tool, item) in obj {
        let Some(latest) = item.get("latest").and_then(Value::as_str) else {
            continue;
        };
        if latest.is_empty() {
            continue;
        }
        list.push(Outdated {
            tool: tool.clone(),
            current: item
                .get("current")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            latest: latest.to_string(),
        });
    }
    list.sort_by(|a, b| a.tool.cmp(&b.tool));
    Ok(list)
}

pub fn parse_registry(raw: &str) -> Vec<RegistryEntry> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(name) = parts.next() else { continue };
        let backends: Vec<String> = parts.map(str::to_string).collect();
        if backends.is_empty() {
            continue;
        }
        out.push(RegistryEntry {
            name: name.to_string(),
            backends,
        });
    }
    out
}

pub fn parse_config_files(raw: &str) -> Vec<ConfigFileInfo> {
    let Ok(root) = serde_json::from_str::<Value>(raw) else {
        return Vec::new();
    };
    let Some(items) = root.as_array() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in items {
        let Some(path) = item.get("path").and_then(Value::as_str) else {
            continue;
        };
        let tools = item
            .get("tools")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        out.push(ConfigFileInfo {
            path: path.to_string(),
            tools,
            is_global: false,
        });
    }
    out
}

pub fn parse_settings(raw: &str) -> Vec<(String, String)> {
    let Ok(root) = serde_json::from_str::<Value>(raw) else {
        return Vec::new();
    };
    let Some(obj) = root.as_object() else {
        return Vec::new();
    };
    let mut out: Vec<(String, String)> = obj
        .iter()
        .map(|(key, value)| (key.clone(), stringify_setting(value)))
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn stringify_setting(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::Null => "—".to_string(),
        Value::Array(items) => items
            .iter()
            .map(stringify_setting)
            .collect::<Vec<_>>()
            .join(", "),
        Value::Object(_) => value.to_string(),
    }
}

pub fn parse_doctor_info(raw: &str) -> BTreeMap<String, String> {
    let mut info = BTreeMap::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        let Some((key, value)) = trimmed.split_once(':') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        if key.is_empty()
            || value.is_empty()
            || key.contains(' ')
            || !key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            continue;
        }
        info.entry(key.to_string())
            .or_insert_with(|| value.to_string());
    }
    info
}

/// Parse the numbered `N warnings found:` / `N problems found:` blocks that
/// `mise doctor` prints so the UI can list each issue separately instead of
/// only showing a count.
pub fn parse_doctor_issues(raw: &str) -> DoctorReport {
    let mut report = DoctorReport::default();
    let lines: Vec<&str> = raw.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim();
        let lower = trimmed.to_ascii_lowercase();
        let header_kind = if trimmed.ends_with(':')
            && lower.chars().next().is_some_and(|c| c.is_ascii_digit())
            && lower.contains("found")
        {
            if lower.contains("warning") {
                Some(true)
            } else if lower.contains("problem") {
                Some(false)
            } else {
                None
            }
        } else {
            None
        };

        let Some(is_warning) = header_kind else {
            i += 1;
            continue;
        };

        let mut issues: Vec<DoctorIssue> = Vec::new();
        let mut current: Option<DoctorIssue> = None;
        i += 1;
        while i < lines.len() {
            let line = lines[i];
            let text = line.trim();
            if text.is_empty() {
                i += 1;
                continue;
            }
            let indented = line.starts_with(' ') || line.starts_with('\t');
            if !indented {
                if let Some((number, rest)) = text.split_once(". ") {
                    if !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()) {
                        if let Some(issue) = current.take() {
                            issues.push(issue);
                        }
                        current = Some(DoctorIssue {
                            title: rest.trim().to_string(),
                            detail: Vec::new(),
                        });
                        i += 1;
                        continue;
                    }
                }
                // Next section ("No problems found", another count header…).
                break;
            }
            match current.as_mut() {
                Some(issue) => issue.detail.push(text.to_string()),
                None => break,
            }
            i += 1;
        }
        if let Some(issue) = current.take() {
            issues.push(issue);
        }
        if is_warning {
            report.warnings.extend(issues);
        } else {
            report.problems.extend(issues);
        }
    }
    report
}

pub fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for next in chars.by_ref() {
                    if next.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

// ---------------------------------------------------------------------------
// Version ordering
// ---------------------------------------------------------------------------

#[cfg(test)]
fn version_is_stable(version: &str) -> bool {
    version_key(version).1
}

fn version_key(version: &str) -> (Vec<u64>, bool) {
    let without_build = version.split('+').next().unwrap_or(version);
    let core = without_build.split('-').next().unwrap_or(without_build);
    let numbers: Vec<u64> = core
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<u64>().ok())
        .collect();
    let stable = !without_build.contains('-') && !core.chars().any(|c| c.is_ascii_alphabetic());
    (numbers, stable)
}

pub fn compare_versions(a: &str, b: &str) -> Ordering {
    let (a_nums, a_stable) = version_key(a);
    let (b_nums, b_stable) = version_key(b);
    let numeric = compare_numeric_vec(&a_nums, &b_nums);
    if numeric != Ordering::Equal {
        return numeric;
    }
    match (a_stable, b_stable) {
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        _ => natural_compare(a, b),
    }
}

fn compare_numeric_vec(a: &[u64], b: &[u64]) -> Ordering {
    let max = a.len().max(b.len());
    for i in 0..max {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        match x.cmp(&y) {
            Ordering::Equal => continue,
            other => return other,
        }
    }
    a.len().cmp(&b.len())
}

fn natural_compare(a: &str, b: &str) -> Ordering {
    let mut ai = a.chars().peekable();
    let mut bi = b.chars().peekable();
    loop {
        match (ai.peek().copied(), bi.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) => {
                if x.is_ascii_digit() && y.is_ascii_digit() {
                    let mut xn = String::new();
                    while let Some(c) = ai.peek().copied() {
                        if c.is_ascii_digit() {
                            xn.push(c);
                            ai.next();
                        } else {
                            break;
                        }
                    }
                    let mut yn = String::new();
                    while let Some(c) = bi.peek().copied() {
                        if c.is_ascii_digit() {
                            yn.push(c);
                            bi.next();
                        } else {
                            break;
                        }
                    }
                    let xv = xn.parse::<u64>().unwrap_or(0);
                    let yv = yn.parse::<u64>().unwrap_or(0);
                    match xv.cmp(&yv) {
                        Ordering::Equal => continue,
                        other => return other,
                    }
                } else {
                    ai.next();
                    bi.next();
                    match x.cmp(&y) {
                        Ordering::Equal => continue,
                        other => return other,
                    }
                }
            }
        }
    }
}

/// Sort newest first, stable releases winning ties over prereleases.
pub fn sorted_versions(raw: &str) -> Vec<String> {
    let mut versions: Vec<String> = raw
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    // Stable releases first (newest -> oldest), prereleases afterwards.
    versions.sort_by(|a, b| {
        let a_stable = version_key(a).1;
        let b_stable = version_key(b).1;
        match (a_stable, b_stable) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            _ => compare_versions(b, a),
        }
    });
    versions.dedup();
    versions
}

pub fn validate_tool_version(tool: &str, version: &str) -> Result<String, String> {
    let tool = tool.trim();
    let version = version.trim();
    if tool.is_empty() {
        return Err("工具名称不能为空".to_string());
    }
    if version.is_empty() {
        return Err("版本号不能为空".to_string());
    }
    if tool.starts_with('-') || version.starts_with('-') {
        return Err("工具名或版本号不能以 - 开头".to_string());
    }
    if tool.chars().any(|c| c.is_whitespace() || c.is_control())
        || version.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err("工具名或版本号不能包含空白字符".to_string());
    }
    Ok(format!("{tool}@{version}"))
}

// ---------------------------------------------------------------------------
// Formatting helpers
// ---------------------------------------------------------------------------

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    if b < MB {
        let v = b / KB;
        return if v >= 100.0 {
            format!("{v:.0} KB")
        } else {
            format!("{v:.1} KB")
        };
    }
    if b < GB {
        let v = b / MB;
        return if v >= 100.0 {
            format!("{v:.0} MB")
        } else {
            format!("{v:.1} MB")
        };
    }
    let v = b / GB;
    if v >= 100.0 {
        format!("{v:.0} GB")
    } else {
        format!("{v:.1} GB")
    }
}

pub fn truncate_chars(input: &str, max: usize) -> String {
    if input.chars().count() <= max {
        return input.to_string();
    }
    let mut out: String = input.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

pub fn short_path(path: &str, max: usize) -> String {
    let normalized = path.replace('\\', "/");
    if normalized.chars().count() <= max {
        return normalized;
    }
    let tail: String = normalized
        .chars()
        .rev()
        .take(max.saturating_sub(1))
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    format!("…{tail}")
}

// ---------------------------------------------------------------------------
// Filesystem helpers
// ---------------------------------------------------------------------------

fn path_key(path: &str) -> String {
    let normalized = path.replace('\\', "/").replace("//", "/");
    if cfg!(windows) {
        normalized.to_lowercase()
    } else {
        normalized
    }
}

pub fn default_global_config_path() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return Some(PathBuf::from(xdg).join("mise").join("config.toml"));
        }
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)?;
    Some(home.join(".config").join("mise").join("config.toml"))
}

#[cfg(windows)]
fn is_reparse_point(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
    meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_reparse_point(_meta: &fs::Metadata) -> bool {
    false
}

pub fn dir_size(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if meta.file_type().is_symlink() || is_reparse_point(&meta) {
        return 0;
    }
    if meta.is_file() {
        return meta.len();
    }
    let mut total = 0u64;
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_symlink() {
                continue;
            }
            let p = entry.path();
            if file_type.is_dir() {
                total = total.saturating_add(dir_size(&p));
            } else if file_type.is_file() {
                if let Ok(m) = entry.metadata() {
                    total = total.saturating_add(m.len());
                }
            }
        }
    }
    total
}

// ---------------------------------------------------------------------------
// High level loaders
// ---------------------------------------------------------------------------

pub fn load_snapshot() -> Result<Snapshot, String> {
    let outdated_handle = thread::spawn(|| -> Result<Vec<Outdated>, String> {
        let out = run_mise(&["outdated", "--json"], Some(Duration::from_secs(30)))?;
        if !out.ok {
            return Err(out.error_tail());
        }
        parse_outdated_json(out.stdout.trim())
    });

    let ls_out = run_mise(&["ls", "--json"], Some(Duration::from_secs(30)))?;
    if !ls_out.ok {
        return Err(ls_out.error_tail());
    }
    let mut versions = parse_ls_json(&ls_out.stdout)?;

    for version in versions.iter_mut() {
        if version.installed {
            if let Some(path) = version.install_path.as_deref() {
                version.size_bytes = dir_size(Path::new(path));
            }
        }
    }
    let tools = group_tools(versions);

    // Version string (best effort, e.g. "2026.11.13 windows-x64 (2026-11-23)").
    let mise_version_full = run_mise(&["--version"], Some(Duration::from_secs(10)))
        .ok()
        .filter(|o| o.ok)
        .map(|o| strip_ansi(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let mise_version = mise_version_full
        .split_whitespace()
        .next()
        .unwrap_or("unknown")
        .to_string();

    // Config files
    let global_candidate = default_global_config_path();
    let mut config_files = run_mise(&["config", "ls", "--json"], Some(Duration::from_secs(20)))
        .ok()
        .filter(|o| o.ok)
        .map(|o| parse_config_files(&o.stdout))
        .unwrap_or_default();
    let global_key = global_candidate
        .as_deref()
        .map(|p| path_key(&p.to_string_lossy()));
    for file in config_files.iter_mut() {
        file.is_global = global_key
            .as_ref()
            .map(|key| key == &path_key(&file.path))
            .unwrap_or(false);
    }
    if !config_files.iter().any(|f| f.is_global) {
        if let Some(candidate) = global_candidate.as_ref().filter(|p| p.exists()) {
            config_files.insert(
                0,
                ConfigFileInfo {
                    path: candidate.to_string_lossy().into_owned(),
                    tools: Vec::new(),
                    is_global: true,
                },
            );
        }
    }
    let config_path = config_files
        .iter()
        .find(|f| f.is_global)
        .map(|f| f.path.clone())
        .or_else(|| config_files.first().map(|f| f.path.clone()));
    let config_text = config_path
        .as_deref()
        .and_then(|p| fs::read_to_string(p).ok())
        .unwrap_or_default();

    // Settings
    let settings = run_mise(&["settings", "ls", "--json"], Some(Duration::from_secs(20)))
        .ok()
        .filter(|o| o.ok)
        .map(|o| parse_settings(&o.stdout))
        .unwrap_or_default();

    // Doctor (also gives us resolved paths and validates the installation)
    let doctor = run_mise(&["doctor"], Some(Duration::from_secs(30)))?;
    let doctor_output = strip_ansi(&format!("{}{}", doctor.stdout, doctor.stderr))
        .trim()
        .to_string();
    let doctor_ok = doctor.ok;
    let doctor_info = parse_doctor_info(&doctor_output);

    let (outdated, outdated_error) = match outdated_handle.join() {
        Ok(Ok(list)) => (list, None),
        Ok(Err(e)) => (Vec::new(), Some(e)),
        Err(_) => (Vec::new(), Some("检查更新失败".to_string())),
    };
    Ok(Snapshot {
        checked_at: now_clock(),
        mise_version,
        tools,
        outdated,
        outdated_error,
        config_path,
        config_text,
        config_files,
        settings,
        doctor_output,
        doctor_ok,
        doctor_info,
    })
}

pub fn load_registry() -> Result<Vec<RegistryEntry>, String> {
    let out = run_mise(&["registry"], Some(Duration::from_secs(25)))?;
    if !out.ok {
        return Err(out.error_tail());
    }
    Ok(parse_registry(&out.stdout))
}

pub fn fetch_remote_versions(tool: &str) -> Result<RemoteVersions, String> {
    if tool.trim().is_empty() || tool.starts_with('-') || tool.chars().any(char::is_whitespace) {
        return Err("无效的工具名称".to_string());
    }
    let out = run_mise(&["ls-remote", tool], Some(Duration::from_secs(90)))?;
    if !out.ok {
        return Err(out.error_tail());
    }
    let all = sorted_versions(&out.stdout);
    let total = all.len();
    Ok(RemoteVersions {
        tool: tool.to_string(),
        // Keep the complete list so the version search can match historical
        // releases; the UI caps each rendered result set at MAX_REMOTE_VERSIONS.
        versions: all,
        total,
    })
}

/// Expand a leading `~` (as printed by `mise doctor`) to the user's home.
pub fn expand_home(path: &str) -> PathBuf {
    let trimmed = path.trim();
    let rest = trimmed
        .strip_prefix("~/")
        .or_else(|| trimmed.strip_prefix("~\\"));
    if let Some(rest) = rest {
        if let Some(home) = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
        {
            return home.join(rest);
        }
    }
    PathBuf::from(trimmed)
}

pub fn open_path(path: &Path) -> Result<(), String> {
    open::that(path).map_err(|e| format!("无法打开 {}：{e}", path.display()))
}

/// Reveal a file in Explorer (selecting it) or open a directory directly.
/// Non-existent paths fall back to the nearest existing ancestor so paths to
/// not-yet-created config files still jump somewhere useful.
pub fn reveal_path(raw: &str) -> Result<(), String> {
    let path = expand_home(raw);
    let mut target = path.clone();
    if !target.exists() {
        while !target.exists() {
            match target.parent() {
                Some(parent) if parent != target => target = parent.to_path_buf(),
                _ => {
                    return Err(format!("路径不存在：{}", path.display()));
                }
            }
        }
    }
    if target.is_dir() {
        return open_path(&target);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut cmd = Command::new("explorer.exe");
        cmd.raw_arg(format!("/select,\"{}\"", target.display()))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(0x0800_0000);
        cmd.spawn()
            .map(|_| ())
            .map_err(|e| format!("无法打开 {}：{e}", target.display()))
    }
    #[cfg(not(windows))]
    {
        let dir = target.parent().unwrap_or(&target);
        open_path(dir)
    }
}

pub fn execute_operation(op: &Operation) -> OpOutcome {
    let started = Instant::now();
    let title = op.title();
    let mut steps: Vec<Vec<String>> = Vec::new();

    match op {
        Operation::Install { tool, version } => {
            if let Err(e) = validate_tool_version(tool, version) {
                return OpOutcome {
                    ok: false,
                    title,
                    detail: e,
                };
            }
            steps.push(vec![
                "--yes".into(),
                "--quiet".into(),
                "install".into(),
                format!("{}@{}", tool.trim(), version.trim()),
            ]);
        }
        Operation::Activate { tool, version } => {
            if let Err(e) = validate_tool_version(tool, version) {
                return OpOutcome {
                    ok: false,
                    title,
                    detail: e,
                };
            }
            steps.push(vec![
                "--yes".into(),
                "--quiet".into(),
                "use".into(),
                "--global".into(),
                format!("{}@{}", tool.trim(), version.trim()),
            ]);
        }
        Operation::Uninstall {
            tool,
            version,
            next_active,
        } => {
            if let Some(next) = next_active {
                if let Err(e) = validate_tool_version(tool, next) {
                    return OpOutcome {
                        ok: false,
                        title,
                        detail: e,
                    };
                }
                steps.push(vec![
                    "--yes".into(),
                    "--quiet".into(),
                    "use".into(),
                    "--global".into(),
                    format!("{}@{}", tool.trim(), next.trim()),
                ]);
            }
            steps.push(vec![
                "--yes".into(),
                "--quiet".into(),
                "uninstall".into(),
                format!("{}@{}", tool.trim(), version.trim()),
            ]);
        }
        Operation::RemoveGlobal { tool } => {
            if tool.trim().is_empty() || tool.starts_with('-') {
                return OpOutcome {
                    ok: false,
                    title,
                    detail: "无效的工具名称".into(),
                };
            }
            steps.push(vec![
                "--yes".into(),
                "--quiet".into(),
                "unuse".into(),
                "--global".into(),
                tool.trim().to_string(),
            ]);
        }
        Operation::Upgrade { tool } => {
            if tool.trim().is_empty() || tool.starts_with('-') {
                return OpOutcome {
                    ok: false,
                    title,
                    detail: "无效的工具名称".into(),
                };
            }
            steps.push(vec![
                "--yes".into(),
                "--quiet".into(),
                "upgrade".into(),
                tool.trim().to_string(),
            ]);
        }
    }

    let cancellable = matches!(op, Operation::Install { .. } | Operation::Upgrade { .. });
    for step in &steps {
        let args: Vec<&str> = step.iter().map(String::as_str).collect();
        let result = if cancellable {
            run_mise_inner(&args, Some(Duration::from_secs(300)), true)
        } else {
            run_mise(&args, Some(Duration::from_secs(300)))
        };
        match result {
            Ok(out) if out.ok => continue,
            Ok(out) => {
                return OpOutcome {
                    ok: false,
                    title,
                    detail: out.error_tail(),
                };
            }
            Err(e) if e == CANCELLED_MARKER => {
                return OpOutcome {
                    ok: false,
                    title,
                    detail: CANCELLED_DETAIL.to_string(),
                };
            }
            Err(e) => {
                return OpOutcome {
                    ok: false,
                    title,
                    detail: format!("{e}（耗时 {:.1}s）", started.elapsed().as_secs_f32()),
                };
            }
        }
    }

    let seconds = started.elapsed().as_secs_f32();
    let detail = if seconds >= 1.0 {
        format!("命令执行成功 · 耗时 {seconds:.1}s")
    } else {
        "命令执行成功".to_string()
    };
    OpOutcome {
        ok: true,
        title,
        detail,
    }
}

#[derive(Clone, Debug)]
pub enum Operation {
    Install {
        tool: String,
        version: String,
    },
    Activate {
        tool: String,
        version: String,
    },
    Uninstall {
        tool: String,
        version: String,
        next_active: Option<String>,
    },
    RemoveGlobal {
        tool: String,
    },
    Upgrade {
        tool: String,
    },
}

impl Operation {
    pub fn title(&self) -> String {
        match self {
            Operation::Install { tool, version } => format!("安装 {tool}@{version}"),
            Operation::Activate { tool, version } => format!("启用 {tool}@{version}"),
            Operation::Uninstall { tool, version, .. } => format!("卸载 {tool}@{version}"),
            Operation::RemoveGlobal { tool } => format!("移除全局工具 {tool}"),
            Operation::Upgrade { tool } => format!("升级 {tool}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ls_json_and_groups_versions() {
        let raw = r#"{
            "node": [
                {"version":"20.19.1","requested_version":"20.19.1","install_path":"D:/mise/node/20","source":{"type":"mise.toml","path":"C:/cfg/config.toml"},"installed":true,"active":true},
                {"version":"22.23.2","install_path":"D:/mise/node/22","installed":true,"active":false},
                {"version":"24.0.0","installed":false,"active":false}
            ],
            "rust": [
                {"version":"1.100.0","requested_version":"latest","install_path":"D:/mise/rust","installed":true,"active":true}
            ]
        }"#;
        let versions = parse_ls_json(raw).unwrap();
        assert_eq!(versions.len(), 4);
        let groups = group_tools(versions);
        assert_eq!(groups[0].name, "node");
        assert_eq!(groups[0].installed_count, 2);
        assert_eq!(groups[0].active_version.as_deref(), Some("20.19.1"));
        assert_eq!(groups[0].latest_installed.as_deref(), Some("22.23.2"));
        // Versions are ordered newest first; a configured-but-missing version
        // stays in the list and is flagged as not installed.
        assert_eq!(groups[0].versions[0].version, "24.0.0");
        assert!(!groups[0].versions[0].installed);
        assert_eq!(groups[0].versions[1].version, "22.23.2");
        assert_eq!(groups[0].versions[2].version, "20.19.1");
        assert!(groups[0].has_installed("22.23.2"));
        assert!(!groups[0].has_installed("24.0.0"));
    }

    #[test]
    fn parses_outdated_json() {
        let raw = r#"{
            "rust": {"name":"rust","requested":"latest","current":"1.100.0","bump":null,"latest":"1.100.1"},
            "java": {"name":"java","requested":"17.0.20","current":"17.0.20","latest":"17.0.20.1+1"}
        }"#;
        let list = parse_outdated_json(raw).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].tool, "java");
        assert_eq!(list[0].latest, "17.0.20.1+1");
        assert_eq!(list[1].current, "1.100.0");
    }

    #[test]
    fn parses_registry_lines() {
        let raw = "node                          core:node\n\npnpm                          aqua:pnpm/pnpm npm:pnpm\nbadline\n";
        let entries = parse_registry(raw);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[1].name, "pnpm");
        assert_eq!(entries[1].backends[0], "aqua:pnpm/pnpm");
        assert_eq!(entries[1].backends.len(), 2);
    }

    #[test]
    fn sorts_remote_versions_newest_first_with_stable_priority() {
        let raw = "20.9.0\n20.10.0\n22.0.0\n27.0.0-alpha.0\n27.0.0-alpha.1\n22.0.0-rc.1\n9.11.2\n1.0.0-rc.2\n1.0.0-rc.10\n";
        let sorted = sorted_versions(raw);
        assert_eq!(
            sorted,
            vec![
                "22.0.0",
                "20.10.0",
                "20.9.0",
                "9.11.2",
                "27.0.0-alpha.1",
                "27.0.0-alpha.0",
                "22.0.0-rc.1",
                "1.0.0-rc.10",
                "1.0.0-rc.2"
            ]
        );
        // Every stable release must rank before every prerelease.
        let first_pre = sorted.iter().position(|v| !version_is_stable(v)).unwrap();
        assert!(sorted[..first_pre].iter().all(|v| version_is_stable(v)));
        assert!(sorted[first_pre..].iter().all(|v| !version_is_stable(v)));
    }

    #[test]
    fn compare_versions_handles_build_metadata_and_letters() {
        assert_eq!(
            compare_versions("17.0.20.1+1", "17.0.20"),
            Ordering::Greater
        );
        assert_eq!(compare_versions("1.100.1", "1.100.0"), Ordering::Greater);
        assert_eq!(compare_versions("20", "20.0.0"), Ordering::Less);
        assert_eq!(compare_versions("b2", "b10"), Ordering::Less);
    }

    #[test]
    fn formats_bytes() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1023), "1023 B");
        assert_eq!(format_bytes(1024), "1.0 KB");
        assert_eq!(format_bytes(116_391_936), "111 MB");
        assert_eq!(format_bytes(9_961_472), "9.5 MB");
        assert_eq!(format_bytes(1_288_490_188), "1.2 GB");
    }

    #[test]
    fn parses_doctor_info() {
        let raw = "mise version: 2026.11.13 windows-x64\ndirs:\n  cache: C:\\Temp\\mise\n  data: D:\\dev-tools\\mise\nshims_on_path: yes\nwarning: something odd\n";
        let info = parse_doctor_info(raw);
        assert_eq!(info.get("cache").unwrap(), "C:\\Temp\\mise");
        assert_eq!(info.get("data").unwrap(), "D:\\dev-tools\\mise");
        assert_eq!(info.get("shims_on_path").unwrap(), "yes");
        assert!(!info.contains_key("mise version"));
    }

    #[test]
    fn parses_doctor_warning_and_problem_sections() {
        let raw = "version: x\n\n2 warnings found:\n\n1. mise shims are shadowed:\n     cargo: C:\\a\n     node: C:\\b\n   Move shims earlier.\n\n2. new mise version 1.2 available\n\n1 problem found:\n\n1. missing shim for tool\n   detail line\n\nNo problems found\n";
        let report = parse_doctor_issues(raw);
        assert_eq!(report.warnings.len(), 2);
        assert_eq!(report.warnings[0].title, "mise shims are shadowed:");
        assert_eq!(
            report.warnings[0].detail,
            vec!["cargo: C:\\a", "node: C:\\b", "Move shims earlier."]
        );
        assert_eq!(report.warnings[1].title, "new mise version 1.2 available");
        assert!(report.warnings[1].detail.is_empty());
        assert_eq!(report.problems.len(), 1);
        assert_eq!(report.problems[0].title, "missing shim for tool");
        assert_eq!(report.problems[0].detail, vec!["detail line"]);

        let clean = parse_doctor_issues("version: x\nNo problems found\n");
        assert!(clean.problems.is_empty());
        assert!(clean.warnings.is_empty());
    }

    #[test]
    fn parses_config_and_settings() {
        let files = parse_config_files(
            r#"[{"path":"C:\\Users\\a\\.config/mise/config.toml","tools":["node","rust"]}]"#,
        );
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].tools.len(), 2);

        let settings = parse_settings(
            r#"{"idiomatic_version_file_enable_tools":["node"],"experimental":true,"jobs":4}"#,
        );
        assert_eq!(settings[0], ("experimental".into(), "true".into()));
        assert_eq!(settings[1].1, "node");
        assert_eq!(settings[2], ("jobs".into(), "4".into()));
    }

    #[test]
    fn validates_tool_versions() {
        assert_eq!(
            validate_tool_version("node", "22.1.0").unwrap(),
            "node@22.1.0"
        );
        assert!(validate_tool_version("node", "22 1").is_err());
        assert!(validate_tool_version("node", "--force").is_err());
        assert!(validate_tool_version("", "1").is_err());
        assert!(validate_tool_version("node", "").is_err());
    }

    #[test]
    fn strips_ansi_sequences() {
        assert_eq!(strip_ansi("\u{1b}[32mok\u{1b}[0m done"), "ok done");
    }

    #[test]
    fn shortens_paths_and_text() {
        assert_eq!(
            short_path("D:\\dev-tools\\mise\\installs", 40),
            "D:/dev-tools/mise/installs"
        );
        assert!(short_path("C:/Users/Administrator/.config/mise/config.toml", 20).starts_with('…'));
        assert_eq!(truncate_chars("你好世界", 3), "你好…");
    }
}
