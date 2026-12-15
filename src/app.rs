use gpui::component::button::{Button, ButtonVariants};
use gpui::component::dialog::DialogFooter;
use gpui::component::input::{InputEvent, InputState};
use gpui::component::notification::Notification;
use gpui::component::sidebar::{Sidebar, SidebarCollapsible, SidebarMenu, SidebarMenuItem};
use gpui::component::{TitleBar, WindowExt};
use gpui::{
    App, ClickEvent, Context, Entity, FontWeight, IntoElement, ParentElement, Render, Styled,
    Window, div, prelude::*, px, rgb,
};

use crate::mise::{
    self, Operation, RegistryEntry, Snapshot, ToolGroup, load_registry, load_snapshot,
    validate_tool_version,
};
use crate::theme;
use crate::widgets::{self, icon};

pub const SIDEBAR_WIDTH: f32 = 236.0;
pub const CONTENT_PADDING: f32 = 32.0;
/// 标题栏整体高度：加高后品牌块与右侧面包屑有足够的上下留白。
pub const TITLEBAR_HEIGHT: f32 = 46.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Overview,
    Tools,
    Discover,
    Config,
    Doctor,
}

impl Page {
    pub const ALL: [Page; 5] = [
        Page::Overview,
        Page::Tools,
        Page::Discover,
        Page::Config,
        Page::Doctor,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Page::Overview => "概览",
            Page::Tools => "工具",
            Page::Discover => "版本库",
            Page::Config => "配置",
            Page::Doctor => "诊断",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Page::Overview => "本地工具链的整体状态，一眼看清。",
            Page::Tools => "查看、切换和卸载每一个已安装的版本。",
            Page::Discover => "从官方注册表发现工具，挑选版本并安装。",
            Page::Config => "全局配置与生效中的设置。",
            Page::Doctor => "检查 mise 环境是否健康、路径是否正确。",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Page::Overview => "layout-dashboard",
            Page::Tools => "package",
            Page::Discover => "compass",
            Page::Config => "file-cog",
            Page::Doctor => "stethoscope",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Info,
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub kind: ToastKind,
    pub title: String,
    pub body: String,
}

#[derive(Clone, Debug)]
pub struct Activity {
    pub time: String,
    pub title: String,
    pub detail: String,
    pub ok: bool,
}

#[derive(Clone, Debug)]
pub struct ConfirmDialog {
    pub title: String,
    pub body: String,
    pub hint: String,
    pub confirm_label: String,
    pub action: Operation,
}

pub struct AppView {
    pub page: Page,
    /// DPI-matched raster size for the 24px titlebar app icon so it draws
    /// texel-for-texel (no GPU downscale from a large bitmap).
    pub titlebar_icon_px: u32,
    pub snapshot: Option<Snapshot>,
    pub load_error: Option<String>,
    pub refreshing: bool,

    pub registry: Vec<RegistryEntry>,
    pub registry_loading: bool,
    pub registry_error: Option<String>,

    pub selected_tool: Option<String>,
    pub tool_filter: Entity<InputState>,

    pub discover_query: Entity<InputState>,
    /// Version search inside the Discover detail panel (filters remote
    /// versions; pressing Enter only re-runs the search, never installs).
    pub version_query: Entity<InputState>,
    pub selected_registry: Option<String>,
    pub remote_tool: Option<String>,
    pub remote_versions: Vec<String>,
    pub remote_total: usize,
    pub remote_loading: bool,
    pub remote_error: Option<String>,
    pub remote_req: u64,
    pub manual_version: Entity<InputState>,

    pub busy: Option<String>,
    pub busy_cancellable: bool,
    /// Toasts are queued from async/event code and flushed as GPUI Kit
    /// notifications on the next frame (when a `Window` is available).
    pending_toasts: Vec<Toast>,
    /// Confirmation dialogs are opened the same way through `Window::defer`.
    pending_dialog: Option<ConfirmDialog>,

    pub activities: Vec<Activity>,
    _subscriptions: Vec<gpui::Subscription>,
}

impl AppView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tool_filter = cx.new(|cx| InputState::new(window, cx).placeholder("筛选已安装的工具…"));
        let discover_query = cx.new(|cx| {
            InputState::new(window, cx).placeholder("搜索工具，例如 node、python、ripgrep…")
        });
        let version_query =
            cx.new(|cx| InputState::new(window, cx).placeholder("搜索版本号，如 20、22 或 rc"));
        let manual_version =
            cx.new(|cx| InputState::new(window, cx).placeholder("版本号，如 22 或 latest"));

        let subscriptions = vec![
            cx.subscribe(&tool_filter, |_this, _, _event: &InputEvent, cx| {
                cx.notify();
            }),
            cx.subscribe(&discover_query, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.submit_discover(cx);
                }
                cx.notify();
            }),
            cx.subscribe(&version_query, |_this, _, _event: &InputEvent, cx| {
                // Live filter + Enter both just refresh the filtered version
                // list; searching never starts an install.
                cx.notify();
            }),
            cx.subscribe(&manual_version, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::PressEnter { .. })
                    && this.page == Page::Tools
                    && let Some(tool) = this.selected_tool.clone()
                {
                    this.install_manual_for(&tool, cx);
                }
                cx.notify();
            }),
        ];

        let start_page = match std::env::var("MISE_DECK_START_PAGE") {
            Ok(value) => match value.trim().to_lowercase().as_str() {
                "tools" => Page::Tools,
                "discover" | "versions" => Page::Discover,
                "config" | "settings" => Page::Config,
                "doctor" | "diagnostics" => Page::Doctor,
                _ => Page::Overview,
            },
            Err(_) => Page::Overview,
        };

        // 标题栏品牌块放大后按 30px 目标挑选物理像素档位，避免 GPU 缩放发虚。
        let icon_target = (30.0 * window.scale_factor()).round().max(16.0) as u32;
        let titlebar_icon_px = [24u32, 30, 36, 42, 48, 60, 72]
            .into_iter()
            .min_by_key(|size| size.abs_diff(icon_target))
            .unwrap_or(24);

        let mut view = Self {
            page: start_page,
            titlebar_icon_px,
            snapshot: None,
            load_error: None,
            refreshing: false,
            registry: Vec::new(),
            registry_loading: false,
            registry_error: None,
            selected_tool: None,
            tool_filter,
            discover_query,
            version_query,
            selected_registry: None,
            remote_tool: None,
            remote_versions: Vec::new(),
            remote_total: 0,
            remote_loading: false,
            remote_error: None,
            remote_req: 0,
            manual_version,
            busy: None,
            busy_cancellable: false,
            pending_toasts: Vec::new(),
            pending_dialog: None,
            activities: Vec::new(),
            _subscriptions: subscriptions,
        };
        view.bootstrap(cx);
        view
    }

    // -----------------------------------------------------------------------
    // Data loading
    // -----------------------------------------------------------------------

    fn bootstrap(&mut self, cx: &mut Context<Self>) {
        self.refresh(cx);
        self.load_registry_async(cx);
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.refreshing || self.busy.is_some() {
            return;
        }
        self.refreshing = true;
        self.busy_cancellable = false;
        // Surface refresh in the same busy pill as install / uninstall so the
        // user always sees an animated loader while mise is working.
        self.busy = Some("正在刷新环境…".to_string());
        self.load_error = None;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async { load_snapshot() })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.refreshing = false;
                view.busy = None;
                view.busy_cancellable = false;
                match result {
                    Ok(snapshot) => {
                        view.load_error = None;
                        view.apply_snapshot(snapshot);
                        cx.notify();
                    }
                    Err(error) => {
                        if view.snapshot.is_some() {
                            view.show_toast(ToastKind::Error, "刷新失败".to_string(), error, cx);
                        } else {
                            view.load_error = Some(error);
                        }
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    pub fn reload_registry(&mut self, cx: &mut Context<Self>) {
        self.load_registry_async(cx);
    }

    fn load_registry_async(&mut self, cx: &mut Context<Self>) {
        self.registry_loading = true;
        self.registry_error = None;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async { load_registry() })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.registry_loading = false;
                match result {
                    Ok(list) => {
                        view.registry = list;
                        view.registry_error = None;
                        if view.page == Page::Discover && view.selected_registry.is_none() {
                            view.auto_select_discover(cx);
                        }
                    }
                    Err(error) => {
                        view.registry_error = Some(error);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn apply_snapshot(&mut self, snapshot: Snapshot) {
        let selection_valid = self
            .selected_tool
            .as_deref()
            .map(|name| {
                snapshot
                    .group(name)
                    .is_some_and(|g| g.installed_count > 0 || g.active_version.is_some())
            })
            .unwrap_or(false);

        if !selection_valid {
            self.selected_tool = snapshot
                .tools
                .iter()
                .find(|g| g.active_version.is_some())
                .or_else(|| snapshot.tools.iter().find(|g| g.installed_count > 0))
                .or_else(|| snapshot.tools.first())
                .map(|g| g.name.clone());
        }
        self.snapshot = Some(snapshot);
    }

    // -----------------------------------------------------------------------
    // Navigation & selection
    // -----------------------------------------------------------------------

    pub fn navigate(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page == page {
            return;
        }
        self.page = page;
        cx.notify();
        if page == Page::Discover && self.selected_registry.is_none() {
            self.auto_select_discover(cx);
        }
    }

    /// 在亮色与深色主题之间切换，并重新投影 GPUI Kit 主题后重绘窗口。
    pub fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        theme::set_dark(!theme::is_dark());
        theme::init_kit_theme(cx);
        theme::save_theme_preference();
        cx.notify();
    }

    pub fn select_tool(&mut self, name: String, cx: &mut Context<Self>) {
        self.selected_tool = Some(name);
        cx.notify();
    }

    pub fn open_tool(&mut self, name: String, cx: &mut Context<Self>) {
        self.selected_tool = Some(name);
        self.page = Page::Tools;
        cx.notify();
    }

    pub fn open_discover_tool(&mut self, name: String, cx: &mut Context<Self>) {
        self.selected_registry = Some(name.clone());
        self.page = Page::Discover;
        self.select_discover_tool(name, cx);
    }

    fn auto_select_discover(&mut self, cx: &mut Context<Self>) {
        if self.registry.is_empty() || self.selected_registry.is_some() {
            return;
        }
        // Prefer the first recommended tool present in the registry (node by
        // default): its remote version query is fast and predictable.
        let candidate = recommended_names()
            .iter()
            .find(|name| self.registry.iter().any(|e| e.name == ***name))
            .map(|name| name.to_string())
            .or_else(|| self.registry.first().map(|e| e.name.clone()));
        if let Some(name) = candidate {
            self.select_discover_tool(name, cx);
        }
    }

    pub fn select_discover_tool(&mut self, name: String, cx: &mut Context<Self>) {
        self.selected_registry = Some(name.clone());
        self.remote_tool = Some(name.clone());
        self.remote_versions.clear();
        self.remote_total = 0;
        self.remote_error = None;
        self.remote_loading = true;
        self.remote_req = self.remote_req.wrapping_add(1);
        let request_id = self.remote_req;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { mise::fetch_remote_versions(&name) })
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.remote_req != request_id {
                    return;
                }
                view.remote_loading = false;
                match result {
                    Ok(remote) => {
                        view.remote_tool = Some(remote.tool);
                        view.remote_versions = remote.versions;
                        view.remote_total = remote.total;
                        view.remote_error = None;
                    }
                    Err(error) => {
                        view.remote_error = Some(error);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn submit_discover(&mut self, cx: &mut Context<Self>) {
        let query = self.discover_query.read(cx).value().trim().to_lowercase();
        if query.is_empty() {
            return;
        }
        let exact = self
            .registry
            .iter()
            .find(|e| e.name.to_lowercase() == query)
            .map(|e| e.name.clone());
        let fuzzy = if exact.is_none() {
            self.registry
                .iter()
                .find(|e| e.name.to_lowercase().contains(&query))
                .map(|e| e.name.clone())
        } else {
            None
        };
        if let Some(name) = exact.or(fuzzy) {
            self.select_discover_tool(name, cx);
        } else {
            self.show_toast(
                ToastKind::Info,
                "没有找到匹配的工具".to_string(),
                format!("注册表中没有与「{}」匹配的工具，换个关键词试试。", query),
                cx,
            );
        }
    }

    // -----------------------------------------------------------------------
    // Operations
    // -----------------------------------------------------------------------

    pub fn request_install(&mut self, tool: &str, version: &str, cx: &mut Context<Self>) {
        if let Err(error) = validate_tool_version(tool, version) {
            self.show_toast(ToastKind::Error, "无法安装".to_string(), error, cx);
            return;
        }
        let version = version.trim();
        if let Some(group) = self.snapshot.as_ref().and_then(|s| s.group(tool)) {
            if group.has_installed(version) {
                self.show_toast(
                    ToastKind::Info,
                    "无需重复安装".to_string(),
                    format!("{tool}@{version} 已经在本机上了。"),
                    cx,
                );
                return;
            }
        }
        self.execute_operation(
            Operation::Install {
                tool: tool.to_string(),
                version: version.to_string(),
            },
            cx,
        );
    }

    pub fn install_manual_for(&mut self, tool: &str, cx: &mut Context<Self>) {
        let version = self.manual_version.read(cx).value().trim().to_string();
        self.request_install(tool, &version, cx);
    }

    pub fn activate_version(&mut self, tool: &str, version: &str, cx: &mut Context<Self>) {
        self.execute_operation(
            Operation::Activate {
                tool: tool.to_string(),
                version: version.to_string(),
            },
            cx,
        );
    }

    pub fn upgrade_tool(&mut self, tool: &str, cx: &mut Context<Self>) {
        self.execute_operation(
            Operation::Upgrade {
                tool: tool.to_string(),
            },
            cx,
        );
    }

    pub fn request_uninstall(&mut self, tool: &str, version: &str, cx: &mut Context<Self>) {
        let Some(snapshot) = self.snapshot.as_ref() else {
            return;
        };
        let Some(group) = snapshot.group(tool) else {
            return;
        };
        let is_active = group.active_version.as_deref() == Some(version);
        let others: Vec<&str> = group
            .versions
            .iter()
            .filter(|v| v.installed && v.version != version)
            .map(|v| v.version.as_str())
            .collect();

        let dialog = if is_active && others.is_empty() {
            ConfirmDialog {
                title: format!("移除 {tool}？"),
                body: format!(
                    "{version} 是 {tool} 当前唯一安装且已启用的版本。继续操作会从全局配置中移除 {tool}，并卸载其不再被使用的版本。"
                ),
                hint: format!("mise unuse --global {tool}"),
                confirm_label: "移除并卸载".to_string(),
                action: Operation::RemoveGlobal {
                    tool: tool.to_string(),
                },
            }
        } else if is_active {
            let next = others[0].to_string();
            ConfirmDialog {
                title: format!("卸载 {tool}@{version}？"),
                body: format!(
                    "该版本正在全局启用。卸载前会自动把 {tool} 切换到 {next}，其他已安装版本不受影响。"
                ),
                hint: format!(
                    "mise use --global {tool}@{next}  &&  mise uninstall {tool}@{version}"
                ),
                confirm_label: "切换并卸载".to_string(),
                action: Operation::Uninstall {
                    tool: tool.to_string(),
                    version: version.to_string(),
                    next_active: Some(next),
                },
            }
        } else {
            ConfirmDialog {
                title: format!("卸载 {tool}@{version}？"),
                body:
                    "该版本没有在全局启用。卸载后如需使用，可以在「版本库」或工具详情中重新安装。"
                        .to_string(),
                hint: format!("mise uninstall {tool}@{version}"),
                confirm_label: "确认卸载".to_string(),
                action: Operation::Uninstall {
                    tool: tool.to_string(),
                    version: version.to_string(),
                    next_active: None,
                },
            }
        };
        self.pending_dialog = Some(dialog);
        cx.notify();
    }

    pub fn execute_operation(&mut self, op: Operation, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            return;
        }
        mise::clear_cancel();
        let cancellable = matches!(op, Operation::Install { .. });
        let busy_label = format!("正在{}…", op.title());
        self.busy = Some(busy_label);
        self.busy_cancellable = cancellable;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let (outcome, snapshot_result) = cx
                .background_executor()
                .spawn(async move {
                    let outcome = mise::execute_operation(&op);
                    let snapshot = if outcome.ok {
                        Some(load_snapshot())
                    } else {
                        None
                    };
                    (outcome, snapshot)
                })
                .await;

            let _ = this.update(cx, |view, cx| {
                view.busy = None;
                view.busy_cancellable = false;
                let outcome_ok = outcome.ok;
                let cancelled = outcome.detail == mise::CANCELLED_DETAIL;
                let title = outcome.title.clone();
                let detail = outcome.detail.clone();
                view.push_activity(
                    title.clone(),
                    if cancelled {
                        "已取消安装，未等待命令完成".to_string()
                    } else {
                        detail.clone()
                    },
                    outcome_ok,
                );

                if let Some(result) = snapshot_result {
                    match result {
                        Ok(snapshot) => {
                            view.load_error = None;
                            view.apply_snapshot(snapshot);
                        }
                        Err(error) => {
                            view.show_toast(
                                ToastKind::Error,
                                "刷新环境失败".to_string(),
                                error,
                                cx,
                            );
                        }
                    }
                } else {
                    // Even a failed/cancelled command can leave partial state
                    // behind; refresh quietly so the UI stays truthful.
                    view.refresh(cx);
                }

                if cancelled {
                    view.show_toast(
                        ToastKind::Info,
                        "已取消安装".to_string(),
                        format!("已停止 {title}。"),
                        cx,
                    );
                } else if outcome_ok {
                    view.show_toast(ToastKind::Success, format!("{title} · 完成"), detail, cx);
                } else {
                    view.show_toast(ToastKind::Error, format!("{title} · 失败"), detail, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn cancel_operation(&mut self, cx: &mut Context<Self>) {
        if !self.busy_cancellable || self.busy.is_none() {
            return;
        }
        mise::request_cancel();
        self.busy_cancellable = false;
        if let Some(label) = self.busy.as_mut() {
            *label = "正在取消安装…".to_string();
        }
        cx.notify();
    }

    fn push_activity(&mut self, title: String, detail: String, ok: bool) {
        self.activities.insert(
            0,
            Activity {
                time: mise::now_clock(),
                title,
                detail: mise::truncate_chars(&detail.replace('\n', " "), 160),
                ok,
            },
        );
        self.activities.truncate(40);
    }

    pub fn show_toast(
        &mut self,
        kind: ToastKind,
        title: String,
        body: String,
        cx: &mut Context<Self>,
    ) {
        self.pending_toasts.push(Toast {
            kind,
            title,
            body: mise::truncate_chars(&body.replace('\n', " "), 180),
        });
        cx.notify();
    }

    pub fn copy_text(&mut self, text: String, label: &str, cx: &mut Context<Self>) {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
        self.show_toast(
            ToastKind::Info,
            "已复制到剪贴板".to_string(),
            label.to_string(),
            cx,
        );
    }

    pub fn open_in_editor(&mut self, path: &str, cx: &mut Context<Self>) {
        match mise::open_path(std::path::Path::new(path)) {
            Ok(()) => {}
            Err(error) => self.show_toast(ToastKind::Error, "无法打开文件".to_string(), error, cx),
        }
    }

    pub fn open_location(&mut self, path: &str, cx: &mut Context<Self>) {
        if let Err(error) = mise::reveal_path(path) {
            self.show_toast(ToastKind::Error, "无法打开位置".to_string(), error, cx);
        }
    }

    // -----------------------------------------------------------------------
    // Shell rendering
    // -----------------------------------------------------------------------

    fn render_sidebar(&self, cx: &mut Context<Self>) -> Sidebar<SidebarMenu> {
        let view = cx.entity();
        let snapshot = self.snapshot.as_ref();
        let installed_count = snapshot.map(|s| s.installed_tool_count()).unwrap_or(0);
        let active_count = snapshot.map(|s| s.active_tool_count()).unwrap_or(0);
        let updates_count = snapshot.map(|s| s.outdated.len()).unwrap_or(0);
        let version = snapshot
            .map(|s| s.mise_version.clone())
            .unwrap_or_else(|| "读取中".to_string());
        let data_dir = snapshot
            .and_then(|s| s.doctor_info.get("data").cloned())
            .unwrap_or_else(|| "读取本地环境…".to_string());
        let refreshing = self.refreshing;

        // SidebarMenuItem fixes its own row height at h_7 (28px at the 16px
        // rem set in `theme::init_kit_theme`) after applying our style, so
        // every row shares that exact height; we only tune horizontal padding,
        // radius and text size here. Consistent rhythm comes from the rem base.
        let item_padding_x = px(10.);
        let item_radius = px(10.);
        let item_text = px(13.5);

        let mut nav_menu = SidebarMenu::new();
        for page in Page::ALL {
            let active = self.page == page;
            let badge_count = match page {
                Page::Tools if installed_count > 0 => {
                    Some((installed_count, theme::mint_deep(), theme::mint_soft()))
                }
                Page::Overview if updates_count > 0 => {
                    Some((updates_count, rgb(0x8A5A12), rgb(0xF8E7C8)))
                }
                _ => None,
            };

            let click_view = view.clone();
            let mut item = SidebarMenuItem::new(page.title())
                .icon(widgets::ink_icon(page.icon(), 18.))
                .active(active)
                .px(item_padding_x)
                .py(px(0.))
                .rounded(item_radius)
                .text_size(item_text)
                .cursor_pointer()
                .on_click(move |_, _window, cx| {
                    click_view.update(cx, |this, cx| this.navigate(page, cx));
                });
            if let Some((count, fg, bg)) = badge_count {
                item = item.suffix(move |_, _| {
                    widgets::count_pill(count.to_string(), fg, bg).into_any_element()
                });
            }
            nav_menu = nav_menu.child(item);
        }

        let busy_now = self.busy.is_some();
        // Sidebar lays its top-level content items out edge-to-edge (only the
        // first / last carry padding), so the action group needs its own top
        // gap + hairline; otherwise its first row touches "诊断".
        let mut action_menu = SidebarMenu::new()
            .mt(px(2.))
            .pt(px(10.))
            .border_t_1()
            .border_color(theme::sidebar_border());
        let discover_view = view.clone();
        action_menu = action_menu.child(
            SidebarMenuItem::new("发现并安装工具")
                .icon(widgets::ink_icon("plus", 18.))
                .px(item_padding_x)
                .py(px(0.))
                .rounded(item_radius)
                .text_size(item_text)
                .cursor_pointer()
                .on_click(move |_, _window, cx| {
                    discover_view.update(cx, |this, cx| this.navigate(Page::Discover, cx));
                }),
        );
        let refresh_view = view.clone();
        let mut refresh_item = SidebarMenuItem::new(if refreshing {
            "正在刷新环境…"
        } else {
            "刷新本地环境"
        })
        .icon(widgets::ink_icon("refresh-cw", 17.))
        .px(item_padding_x)
        .py(px(0.))
        .rounded(item_radius)
        .text_size(item_text)
        .disable(refreshing || busy_now)
        .when(!(refreshing || busy_now), |item| item.cursor_pointer())
        .on_click(move |_, _window, cx| {
            refresh_view.update(cx, |this, cx| this.refresh(cx));
        });
        if refreshing {
            refresh_item = refresh_item.suffix(|_, _| widgets::spinner(14., theme::lime()));
        }
        action_menu = action_menu.child(refresh_item);

        let status_color = if snapshot.is_some() {
            theme::lime()
        } else {
            rgb(0xF2C477)
        };
        let data_dir_for_click = data_dir.clone();
        let data_path_exists = snapshot.is_some();
        let footer = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .w_full()
            .child(
                div()
                    .w_full()
                    .p(px(13.))
                    .rounded(px(14.))
                    .bg(theme::sidebar_elevated())
                    .border_1()
                    .border_color(theme::sidebar_border())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(widgets::dot_label("mise 已就绪", status_color))
                            .child(
                                div()
                                    .font_family(theme::FONT_MONO)
                                    .text_size(px(10.5))
                                    .text_color(theme::sidebar_muted())
                                    .child(format!("v{version}")),
                            ),
                    )
                    .child(
                        div()
                            .mt(px(9.))
                            .text_size(px(11.))
                            .text_color(theme::sidebar_muted())
                            .child(format!(
                                "{installed_count} 个工具 · {active_count} 个已启用 · {updates_count} 项更新"
                            )),
                    )
                    .child(
                        div()
                            .id("sidebar-data-path")
                            .mt(px(5.))
                            .font_family(theme::FONT_MONO)
                            .text_size(px(9.5))
                            .text_color(rgb(0x5C6F67))
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .when(data_path_exists, |el| {
                                el.cursor_pointer()
                                    .hover(|style| style.text_color(theme::lime()))
                                    .on_click(on_click_view(cx, move |this, cx| {
                                        this.open_location(&data_dir_for_click, cx);
                                    }))
                            })
                            .child(mise::short_path(&data_dir, 32)),
                    ),
            );

        Sidebar::new("main-sidebar")
            .w(px(SIDEBAR_WIDTH))
            .h_full()
            .collapsible(SidebarCollapsible::None)
            .child(nav_menu)
            .child(action_menu)
            .footer(footer)
    }

    fn render_titlebar(&self, cx: &mut Context<Self>) -> TitleBar {
        TitleBar::new().h(px(TITLEBAR_HEIGHT)).pl(px(0.)).child(
            div()
                .flex()
                .items_center()
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(px(10.))
                        // 多 1px 盖住 TitleBar 45px 内容区底部露出的一条画布底色。
                        .h(px(TITLEBAR_HEIGHT + 1.))
                        .w(px(SIDEBAR_WIDTH))
                        .px(px(15.))
                        .bg(theme::sidebar())
                        .border_b_1()
                        .border_color(theme::sidebar_border())
                        .child(
                            gpui::img(format!("app-icon-{}.png", self.titlebar_icon_px))
                                .size(px(30.))
                                .flex_none(),
                        )
                        .child(
                            div()
                                .font_family(theme::FONT_DISPLAY)
                                .font_weight(FontWeight::BOLD)
                                .text_size(px(16.))
                                .line_height(px(20.))
                                .text_color(rgb(0xF6FAF7))
                                .child("mise deck"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .flex_1()
                        .min_w(px(0.))
                        .h_full()
                        .px(px(24.))
                        .child(
                            div()
                                .font_family(theme::FONT_MONO)
                                .text_size(px(10.5))
                                .text_color(theme::text_muted())
                                .child("MISE DECK"),
                        )
                        .child(icon("chevron-right", 12., rgb(0xB9B3A7)))
                        .child(
                            div()
                                .text_size(px(11.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::text_secondary())
                                .child(self.page.title()),
                        )
                        .child(div().flex_1())
                        .child(
                            // 用 GPUI Kit Button（ghost）：它在 mouse down 时会
                            // prevent_default，不会被 TitleBar 的拖动监听吞掉点击。
                            Button::new("theme-toggle")
                                .ghost()
                                .icon(widgets::component_icon(
                                    if theme::is_dark() {
                                        "icons/sun.svg"
                                    } else {
                                        "icons/moon.svg"
                                    },
                                    14.,
                                    theme::text_muted(),
                                ))
                                .w(px(24.))
                                .h(px(24.))
                                .cursor_pointer()
                                .on_mouse_down(gpui::MouseButton::Left, |_, window, cx| {
                                    // TitleBar 自己监听 mouse down 做窗口拖动；这里
                                    // 阻止事件继续冒泡，点击才能稳定落到按钮上。
                                    window.prevent_default();
                                    cx.stop_propagation();
                                })
                                .on_click(on_click_view(cx, |this, cx| this.toggle_theme(cx))),
                        ),
                ),
        )
    }

    fn render_busy(
        &self,
        label: String,
        cancellable: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        // Anchored bottom-right: the top-right corner belongs to the page
        // header controls (which already swap their refresh glyph for a
        // spinner) and to GPUI Kit notifications.
        div()
            .id("busy-pill")
            .occlude()
            .absolute()
            .bottom(px(20.))
            .right(px(26.))
            .flex()
            .items_center()
            .gap(px(10.))
            .h(px(46.))
            .px(px(16.))
            .rounded(px(14.))
            .bg(theme::ink())
            .border_1()
            .border_color(rgb(0x30483D))
            .shadow(vec![
                gpui::BoxShadow::new(px(0.), px(8.), theme::alpha(0x050B08, 0.24).into())
                    .blur_radius(px(24.)),
            ])
            .child(widgets::spinner(16., theme::lime()))
            .child(
                div()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(0xF5FAF6))
                    .child(label),
            )
            .when(cancellable, |el| {
                el.child(
                    div()
                        .id("busy-cancel")
                        .flex()
                        .items_center()
                        .justify_center()
                        .h(px(28.))
                        .px(px(11.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(theme::alpha(0xFFFFFF, 0.18))
                        .bg(theme::alpha(0xFFFFFF, 0.08))
                        .text_size(px(11.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(0xF5FAF6))
                        .cursor_pointer()
                        .hover(|style| style.bg(theme::alpha(0xFFFFFF, 0.16)))
                        .on_click(on_click_view(cx, |this, cx| {
                            this.cancel_operation(cx);
                        }))
                        .child("取消安装"),
                )
            })
    }

    fn render_loading(&self) -> gpui::Div {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(18.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(64.))
                    .rounded(px(20.))
                    .bg(theme::ink())
                    .font_family(theme::FONT_DISPLAY)
                    .font_weight(FontWeight::BLACK)
                    .text_size(px(34.))
                    .text_color(theme::lime())
                    .child("m"),
            )
            .child(
                div()
                    .text_size(px(18.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::text())
                    .child("正在读取本地 mise 环境"),
            )
            .child(widgets::spinner(15., theme::mint_deep()))
    }

    fn render_load_error(&self, error: &str, cx: &mut Context<Self>) -> gpui::Div {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                widgets::card()
                    .w(px(560.))
                    .p(px(28.))
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(icon("circle-alert", 22., theme::danger()))
                            .child(
                                div()
                                    .text_size(px(18.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme::text())
                                    .child("没有读到 mise 环境"),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(theme::text_secondary())
                            .child(
                                "请确认已安装 mise 并加入 PATH，或设置 MISE_BIN 指向可执行文件。",
                            ),
                    )
                    .child(
                        div()
                            .p(px(14.))
                            .rounded(px(12.))
                            .bg(theme::terminal_bg())
                            .font_family(theme::FONT_MONO)
                            .text_size(px(11.5))
                            .text_color(rgb(0xF2B8B3))
                            .child(error.to_string()),
                    )
                    .child(
                        div().flex().justify_end().child(
                            widgets::primary_button(
                                "retry-load",
                                "重新读取",
                                Some("refresh-cw"),
                                true,
                            )
                            .on_click(on_click_view(cx, |this, cx| this.refresh(cx))),
                        ),
                    ),
            )
    }
}

/// Bridge GPUI Kit / GPUI Component callbacks (`Fn(&ClickEvent, &mut Window, &mut App)`)
/// back into `AppView` methods.
pub fn on_click_view<F>(
    cx: &mut Context<AppView>,
    f: F,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static
where
    F: Fn(&mut AppView, &mut Context<AppView>) + 'static,
{
    let view = cx.entity();
    move |_event, _window, cx| {
        view.update(cx, |this, cx| f(this, cx));
    }
}

fn open_uninstall_dialog(
    window: &mut Window,
    cx: &mut App,
    view: Entity<AppView>,
    dialog_data: ConfirmDialog,
) {
    let ConfirmDialog {
        title,
        body,
        hint,
        confirm_label,
        action,
    } = dialog_data;

    window.open_dialog(cx, move |dialog, _window, _cx| {
        let confirm_view = view.clone();
        let confirm_action = action.clone();
        let title = title.clone();
        let body = body.clone();
        let hint = hint.clone();
        let confirm_label = confirm_label.clone();

        dialog
            .w(px(468.))
            .close_button(false)
            .overlay_closable(true)
            .title(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(38.))
                            .rounded(px(12.))
                            .bg(theme::danger_soft())
                            .child(icon("trash-2", 18., theme::danger())),
                    )
                    .child(
                        div()
                            .text_size(px(18.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::text())
                            .child(title),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .pt(px(2.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .line_height(px(22.))
                            .text_color(theme::text_secondary())
                            .child(body),
                    )
                    .child(
                        div()
                            .w_full()
                            .p(px(12.))
                            .rounded(px(10.))
                            .bg(theme::surface_alt())
                            .border_1()
                            .border_color(theme::border())
                            .font_family(theme::FONT_MONO)
                            .text_size(px(11.))
                            .line_height(px(18.))
                            .text_color(theme::text_secondary())
                            .child(format!("$ {hint}")),
                    ),
            )
            .footer(
                DialogFooter::new()
                    .child(
                        Button::new("confirm-cancel")
                            .outline()
                            .label("取消")
                            .h(px(34.))
                            .px(px(13.))
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .on_click(|_, window, cx| {
                                window.close_dialog(cx);
                            }),
                    )
                    .child(
                        Button::new("confirm-ok")
                            .danger()
                            .label(confirm_label)
                            .h(px(34.))
                            .px(px(14.))
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .on_click(move |_, window, cx| {
                                window.close_dialog(cx);
                                let action = confirm_action.clone();
                                confirm_view.update(cx, |this, cx| {
                                    this.execute_operation(action, cx);
                                });
                            }),
                    ),
            )
    });
}

impl Render for AppView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Flush notifications queued by async tasks / event handlers.
        for toast in std::mem::take(&mut self.pending_toasts) {
            let note = match toast.kind {
                ToastKind::Success => Notification::success(toast.body)
                    .title(toast.title)
                    .autohide(true),
                ToastKind::Error => Notification::error(toast.body)
                    .title(toast.title)
                    .autohide(true),
                ToastKind::Info => Notification::info(toast.body)
                    .title(toast.title)
                    .autohide(true),
            };
            window.defer(cx, move |window, cx| {
                window.push_notification(note, cx);
            });
        }
        if let Some(dialog) = self.pending_dialog.take() {
            let view = cx.entity();
            window.defer(cx, move |window, cx| {
                open_uninstall_dialog(window, cx, view, dialog);
            });
        }

        let titlebar = self.render_titlebar(cx);
        let sidebar = self.render_sidebar(cx);

        let body = if self.snapshot.is_none() {
            if let Some(error) = self.load_error.clone() {
                self.render_load_error(&error, cx).into_any_element()
            } else {
                self.render_loading().into_any_element()
            }
        } else {
            match self.page {
                Page::Overview => self.render_overview(cx),
                Page::Tools => self.render_tools(cx),
                Page::Discover => self.render_discover(cx),
                Page::Config => self.render_config(cx),
                Page::Doctor => self.render_doctor(cx),
            }
        };

        div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme::canvas())
            .font_family(theme::FONT_UI)
            .text_color(theme::text())
            .child(titlebar)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h(px(0.))
                    .w_full()
                    .min_w(px(0.))
                    .child(sidebar)
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .h_full()
                            .overflow_hidden()
                            .bg(theme::canvas())
                            .child(body),
                    ),
            )
            .when_some(
                self.busy.clone().filter(|_| self.snapshot.is_some()),
                |el, label| el.child(self.render_busy(label, self.busy_cancellable, cx)),
            )
    }
}

pub fn recommended_names() -> &'static [&'static str] {
    &[
        "node",
        "python",
        "rust",
        "go",
        "java",
        "bun",
        "deno",
        "uv",
        "pnpm",
        "zig",
        "ruby",
        "php",
        "dotnet",
        "terraform",
        "kubectl",
        "ripgrep",
        "jq",
        "fd",
        "helm",
        "poetry",
    ]
}

pub fn format_tool_source(snapshot: &Snapshot, group: &ToolGroup) -> String {
    if let Some(source) = group.source.as_deref() {
        let label = snapshot
            .config_files
            .iter()
            .find(|f| f.path.replace('\\', "/") == source.replace('\\', "/"))
            .map(|f| {
                if f.is_global {
                    "全局配置".to_string()
                } else {
                    mise::short_path(&f.path, 30)
                }
            })
            .unwrap_or_else(|| mise::short_path(source, 30));
        label
    } else {
        "未写入配置".to_string()
    }
}
