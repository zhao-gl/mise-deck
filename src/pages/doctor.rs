use gpui::component::scroll::ScrollableElement;
use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, Rgba, Styled, div,
    linear_color_stop, linear_gradient, prelude::*, px, rgb,
};

use crate::app::{AppView, CONTENT_PADDING, Page, on_click_view};
use crate::mise;
use crate::pages::page_header;
use crate::theme;
use crate::widgets::{badge, card, icon, icon_button, primary_button};

impl AppView {
    pub(crate) fn render_doctor(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(snapshot) = self.snapshot.as_ref() else {
            return div().into_any_element();
        };
        let refreshing = self.refreshing;
        let output = snapshot.doctor_output.clone();
        let doctor_ok = snapshot.doctor_ok;
        let info = snapshot.doctor_info.clone();
        let version = snapshot.mise_version.clone();
        let report = mise::parse_doctor_issues(&output);
        let mut problem_items = report.problems;
        let warning_items = report.warnings;
        if !doctor_ok && problem_items.is_empty() {
            problem_items.push(mise::DoctorIssue {
                title: "mise doctor 执行失败".to_string(),
                detail: Vec::new(),
            });
        }
        let problems = problem_items.len();
        let warning_count = warning_items.len();
        let healthy = problems == 0;
        let has_warnings = warning_count > 0;
        let data_dir = info.get("data").cloned();

        let copy_report_text = output.clone();
        let open_data_dir = data_dir.clone();

        let header = page_header(
            "诊断",
            Page::Doctor.subtitle(),
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    icon_button(
                        "doctor-copy-report",
                        "copy",
                        theme::text_secondary(),
                        !output.is_empty(),
                        36.,
                    )
                    .on_click(on_click_view(cx, move |this, cx| {
                        this.copy_text(copy_report_text.clone(), "mise doctor 的完整诊断报告", cx);
                    })),
                )
                .when(data_dir.is_some(), |el| {
                    let dir = open_data_dir.clone();
                    el.child(
                        icon_button(
                            "doctor-open-data",
                            "folder-open",
                            theme::text_secondary(),
                            true,
                            36.,
                        )
                        .on_click(on_click_view(cx, move |this, cx| {
                            if let Some(dir) = dir.clone() {
                                if let Err(error) = mise::open_path(std::path::Path::new(&dir)) {
                                    this.show_toast(
                                        crate::app::ToastKind::Error,
                                        "无法打开数据目录".to_string(),
                                        error,
                                        cx,
                                    );
                                }
                            }
                        })),
                    )
                })
                .child(
                    primary_button(
                        "doctor-recheck",
                        "重新检查",
                        Some("stethoscope-bold"),
                        !refreshing,
                    )
                    .on_click(on_click_view(cx, |this, cx| {
                        this.refresh(cx);
                    })),
                ),
        );

        // ------------------------------------------------------------------
        // Health banner
        // ------------------------------------------------------------------
        // 健康横幅的渐变底色：亮色用浅色卡片，暗色用对应的深色底。
        let tone = |light: u32, dark: u32| if theme::is_dark() { dark } else { light };
        let (title, subtitle, accent, soft, icon_name, grad_a, grad_b, border_color) = if !healthy {
            (
                "发现需要处理的问题",
                "mise doctor 报告了异常。".to_string(),
                theme::danger(),
                theme::danger_soft(),
                "triangle-alert",
                tone(0xFBEDEB, 0x2A1A18),
                tone(0xFFFBF9, 0x1B1513),
                tone(0xEFD3CF, 0x4A2C29),
            )
        } else if has_warnings {
            (
                "环境可用，有几点提醒",
                format!("mise doctor 没有发现阻塞问题，有 {warning_count} 条提醒。"),
                theme::warn(),
                theme::warn_soft(),
                "shield-check",
                tone(0xFCF3E4, 0x2B2517),
                tone(0xFEFCF7, 0x181713),
                tone(0xEFDABC, 0x4B3D25),
            )
        } else {
            (
                "一切就绪",
                "mise doctor 检查通过，没有发现任何问题。".to_string(),
                theme::mint_deep(),
                theme::mint_soft(),
                "shield-check",
                tone(0xE5F4EC, 0x162A22),
                tone(0xFAFCF8, 0x121916),
                tone(0xC5E4D3, 0x2C5344),
            )
        };

        let health_banner = div()
            .w_full()
            .p(px(22.))
            .rounded(px(20.))
            .border_1()
            .border_color(rgb(border_color))
            .bg(linear_gradient(
                122.,
                linear_color_stop(rgb(grad_a), 0.),
                linear_color_stop(rgb(grad_b), 1.),
            ))
            .flex()
            .items_center()
            .gap(px(16.))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(52.))
                    .rounded(px(16.))
                    .bg(soft)
                    .child(icon(icon_name, 25., accent)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        div()
                            .text_size(px(20.))
                            .line_height(px(26.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::text())
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(theme::text_secondary())
                            .child(subtitle),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(22.))
                    .child(doctor_stat(
                        problems.to_string(),
                        "问题",
                        if problems == 0 {
                            theme::mint_deep()
                        } else {
                            theme::danger()
                        },
                    ))
                    .child(doctor_stat(
                        warning_count.to_string(),
                        "提醒",
                        if warning_count == 0 {
                            theme::mint_deep()
                        } else {
                            theme::warn()
                        },
                    ))
                    .child(doctor_stat(
                        format!("v{}", mise::truncate_chars(&version, 10)),
                        "mise",
                        theme::text(),
                    )),
            );

        // ------------------------------------------------------------------
        // Terminal output
        // ------------------------------------------------------------------
        let console_lines: Vec<AnyElement> = if output.is_empty() {
            vec![
                div()
                    .px(px(18.))
                    .py(px(16.))
                    .font_family(theme::FONT_MONO)
                    .text_size(px(11.5))
                    .text_color(theme::terminal_muted())
                    .child("暂无诊断输出。")
                    .into_any_element(),
            ]
        } else {
            output
                .lines()
                .map(|line| {
                    let (color, bold) = doctor_line_color(line);
                    let line_height = if line.trim().is_empty() {
                        px(10.)
                    } else {
                        px(20.)
                    };
                    div()
                        .px(px(18.))
                        .min_h(line_height)
                        .line_height(line_height)
                        .font_family(theme::FONT_MONO)
                        .text_size(px(11.8))
                        .text_color(color)
                        .when(bold, |el| el.font_weight(FontWeight::SEMIBOLD))
                        .whitespace_normal()
                        .child(if line.is_empty() {
                            " ".to_string()
                        } else {
                            line.to_string()
                        })
                        .into_any_element()
                })
                .collect()
        };

        // 固定高度 = 系统信息 386 + 间距 14 + 常用维护命令 325 = 725px，
        // 与右侧栏等高；终端输出超出时由 doctor-console-scroll 内部滚动。
        const DOCTOR_CONSOLE_HEIGHT: f32 = 725.0;
        let console_card = div()
            .flex()
            .flex_col()
            .flex_1()
            .h(px(DOCTOR_CONSOLE_HEIGHT))
            .min_w(px(0.))
            .rounded(px(18.))
            .overflow_hidden()
            .border_1()
            .border_color(theme::terminal_border())
            .bg(theme::terminal_bg())
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_between()
                    .h(px(46.))
                    .px(px(16.))
                    .bg(rgb(0x121C18))
                    .rounded_tl(px(18.))
                    .rounded_tr(px(18.))
                    .border_b_1()
                    .border_color(rgb(0x1E2C27))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(div().size(px(9.)).rounded_full().bg(rgb(0xE0685E)))
                                    .child(div().size(px(9.)).rounded_full().bg(rgb(0xE6B04B)))
                                    .child(div().size(px(9.)).rounded_full().bg(rgb(0x64B980))),
                            )
                            .child(
                                div()
                                    .font_family(theme::FONT_MONO)
                                    .text_size(px(11.))
                                    .text_color(rgb(0xA9BAB2))
                                    .child("mise doctor"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .text_size(px(10.5))
                            .text_color(theme::terminal_muted())
                            .child(icon("terminal", 12., theme::terminal_muted()))
                            .child(format!("{} 行输出", output.lines().count())),
                    ),
            )
            .child(
                div()
                    .id("doctor-console-scroll")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scrollbar()
                    .rounded_bl(px(18.))
                    .rounded_br(px(18.))
                    .py(px(12.))
                    .children(console_lines),
            );

        // ------------------------------------------------------------------
        // Right rail: system info + maintenance commands
        // ------------------------------------------------------------------
        let info_rows_spec: [(&str, &str, bool); 7] = [
            ("mise 版本", "version", false),
            ("数据目录", "data", true),
            ("配置目录", "config", true),
            ("缓存目录", "cache", true),
            ("Shims 目录", "shims", true),
            ("状态目录", "state", true),
            ("Shims 在 PATH 中", "shims_on_path", false),
        ];
        let mut info_rows: Vec<AnyElement> = Vec::new();
        for (label, key, copyable) in info_rows_spec {
            let Some(value) = info.get(key).cloned() else {
                continue;
            };
            let copy_value = value.clone();
            let open_value = value.clone();
            info_rows.push(
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .flex_1()
                            .min_w(px(0.))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(theme::text_muted())
                                    .child(label),
                            )
                            .child(
                                div()
                                    .id(format!("doctor-path-{key}"))
                                    .font_family(theme::FONT_MONO)
                                    .text_size(px(10.8))
                                    .line_height(px(17.))
                                    .text_color(theme::text_secondary())
                                    .whitespace_normal()
                                    .when(copyable, |el| {
                                        el.cursor_pointer()
                                            .hover(|style| style.text_color(theme::mint_deep()))
                                            .on_click(on_click_view(cx, move |this, cx| {
                                                this.open_location(&open_value.clone(), cx);
                                            }))
                                    })
                                    .child(value),
                            ),
                    )
                    .when(copyable, |el| {
                        el.child(
                            div()
                                .id(format!("doctor-copy-{key}"))
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .size(px(24.))
                                .rounded(px(7.))
                                .cursor_pointer()
                                .hover(|s| s.bg(theme::hover_surface()))
                                .on_click(on_click_view(cx, move |this, cx| {
                                    this.copy_text(copy_value.clone(), "目录路径", cx);
                                }))
                                .child(icon("copy", 13., theme::text_muted())),
                        )
                    })
                    .into_any_element(),
            );
        }

        let info_card = card()
            .w_full()
            .p(px(18.))
            .flex()
            .flex_col()
            .gap(px(13.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(icon("info", 16., theme::text_muted()))
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::text())
                            .child("系统信息"),
                    ),
            )
            .when(info_rows.is_empty(), |el| {
                el.child(
                    div()
                        .text_size(px(11.5))
                        .text_color(theme::text_muted())
                        .child("未能从诊断输出中解析出系统路径。"),
                )
            })
            .when(!info_rows.is_empty(), |el| {
                el.child(div().flex().flex_col().gap(px(10.)).children(info_rows))
            });

        let commands: [(&str, &str); 4] = [
            ("mise doctor", "重新运行完整环境检查"),
            ("mise reshim", "修复或补全工具 shims"),
            ("mise prune", "清理不再被引用的版本"),
            ("mise ls --json", "查看原始工具清单"),
        ];
        let command_rows: Vec<AnyElement> = commands
            .iter()
            .map(|(command, desc)| {
                let copy_cmd = command.to_string();
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .p(px(10.))
                    .rounded(px(10.))
                    .bg(theme::surface_alt())
                    .border_1()
                    .border_color(theme::border())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .flex_1()
                            .min_w(px(0.))
                            .child(
                                div()
                                    .font_family(theme::FONT_MONO)
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child(*command),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(theme::text_muted())
                                    .child(*desc),
                            ),
                    )
                    .child(
                        div()
                            .id(format!("doctor-cmd-{command}"))
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(26.))
                            .rounded(px(7.))
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::hover_surface()))
                            .on_click(on_click_view(cx, move |this, cx| {
                                this.copy_text(copy_cmd.clone(), "维护命令", cx);
                            }))
                            .child(icon("copy", 13., theme::text_muted())),
                    )
                    .into_any_element()
            })
            .collect();

        let command_card = card()
            .w_full()
            .p(px(18.))
            .flex()
            .flex_col()
            .gap(px(11.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(icon("zap", 15., theme::text_muted()))
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::text())
                            .child("常用维护命令"),
                    ),
            )
            .child(div().flex().flex_col().gap(px(7.)).children(command_rows));

        let right_rail = div()
            .flex()
            .flex_none()
            .w(px(334.))
            .flex_col()
            .gap(px(14.))
            .child(info_card)
            .child(command_card);

        let issues_row = div()
            .flex()
            .items_start()
            .gap(px(16.))
            .w_full()
            .mt(px(16.))
            .child(doctor_issue_card(
                "问题",
                if problems == 0 {
                    "circle-check"
                } else {
                    "circle-alert"
                },
                problems,
                if problems == 0 {
                    theme::mint_deep()
                } else {
                    theme::danger()
                },
                if problems == 0 {
                    theme::mint_soft()
                } else {
                    theme::danger_soft()
                },
                &problem_items,
                "没有发现问题",
                "circle-check",
            ))
            .child(doctor_issue_card(
                "提醒",
                if warning_count == 0 {
                    "shield-check"
                } else {
                    "triangle-alert"
                },
                warning_count,
                if warning_count == 0 {
                    theme::mint_deep()
                } else {
                    theme::warn()
                },
                if warning_count == 0 {
                    theme::mint_soft()
                } else {
                    theme::warn_soft()
                },
                &warning_items,
                "没有提醒",
                "shield-check",
            ));

        div()
            .id("doctor-scroll")
            .size_full()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .px(px(CONTENT_PADDING))
                    .pt(px(10.))
                    .pb(px(32.))
                    .child(header)
                    .child(health_banner)
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(18.))
                            .w_full()
                            .mt(px(18.))
                            .child(console_card)
                            .child(right_rail),
                    )
                    .child(issues_row),
            )
            .into_any_element()
    }
}

#[allow(clippy::too_many_arguments)]
fn doctor_issue_card(
    title: &'static str,
    header_icon: &'static str,
    count: usize,
    accent: Rgba,
    soft: Rgba,
    items: &[mise::DoctorIssue],
    empty_text: &'static str,
    empty_icon: &'static str,
) -> AnyElement {
    let mut rows: Vec<AnyElement> = Vec::new();
    if items.is_empty() {
        rows.push(
            div()
                .flex()
                .items_center()
                .gap(px(9.))
                .p(px(12.))
                .rounded(px(12.))
                .bg(theme::surface_alt())
                .border_1()
                .border_color(theme::border())
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(px(24.))
                        .rounded(px(8.))
                        .bg(soft)
                        .child(icon(empty_icon, 14., accent)),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_secondary())
                        .child(empty_text),
                )
                .into_any_element(),
        );
    } else {
        for (index, issue) in items.iter().enumerate() {
            let mut item = div()
                .flex()
                .flex_col()
                .gap(px(5.))
                .p(px(12.))
                .rounded(px(12.))
                .bg(theme::surface_alt())
                .border_1()
                .border_color(theme::border())
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(8.))
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .size(px(20.))
                                .rounded(px(6.))
                                .bg(soft)
                                .text_size(px(10.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(accent)
                                .child((index + 1).to_string()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .text_size(px(12.))
                                .line_height(px(18.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::text())
                                .child(issue.title.clone()),
                        ),
                );
            let max_detail = 8;
            for line in issue.detail.iter().take(max_detail) {
                item = item.child(
                    div()
                        .pl(px(28.))
                        .font_family(theme::FONT_MONO)
                        .text_size(px(10.5))
                        .line_height(px(17.))
                        .text_color(theme::text_secondary())
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(line.clone()),
                );
            }
            if issue.detail.len() > max_detail {
                item = item.child(
                    div()
                        .pl(px(28.))
                        .text_size(px(10.5))
                        .text_color(theme::text_muted())
                        .child(format!(
                            "… 另有 {} 行，见上方 mise doctor 完整输出",
                            issue.detail.len() - max_detail
                        )),
                );
            }
            rows.push(item.into_any_element());
        }
    }

    card()
        .flex_1()
        .min_w(px(0.))
        .p(px(16.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .child(icon(header_icon, 15., accent))
                        .child(
                            div()
                                .text_size(px(13.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme::text())
                                .child(title),
                        ),
                )
                .child(badge(count.to_string(), accent, soft, false)),
        )
        .child(div().flex().flex_col().gap(px(8.)).children(rows))
        .into_any_element()
}

fn doctor_stat(value: String, label: &'static str, color: Rgba) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_end()
        .gap(px(2.))
        .child(
            div()
                .font_family(theme::FONT_DISPLAY)
                .font_weight(FontWeight::BOLD)
                .text_size(px(19.))
                .line_height(px(24.))
                .text_color(color)
                .child(value),
        )
        .child(
            div()
                .text_size(px(10.5))
                .text_color(theme::text_muted())
                .child(label),
        )
}

fn doctor_line_color(line: &str) -> (Rgba, bool) {
    let lower = line.to_lowercase();
    let trimmed = line.trim();
    if lower.contains("no problems found") {
        (theme::terminal_green(), true)
    } else if lower.contains("warning")
        || lower.contains("error")
        || (trimmed.chars().next().is_some_and(|c| c.is_ascii_digit()) && trimmed.contains(". "))
    {
        (theme::terminal_amber(), true)
    } else if !line.starts_with(' ') && trimmed.ends_with(':') {
        (rgb(0xB8D8C8), true)
    } else if line.starts_with("    ") || line.starts_with("  ") {
        (rgb(0xA7B8B0), false)
    } else {
        (theme::terminal_text(), false)
    }
}
