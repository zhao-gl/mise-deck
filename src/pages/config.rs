use gpui::component::scroll::ScrollableElement;
use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb,
};

use crate::app::{AppView, CONTENT_PADDING, Page, on_click_view};
use crate::mise;
use crate::pages::page_header;
use crate::theme;
use crate::widgets::{self, badge, card, icon, primary_button, soft_button};

impl AppView {
    pub(crate) fn render_config(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(snapshot) = self.snapshot.as_ref() else {
            return div().into_any_element();
        };
        let refreshing = self.refreshing;
        let busy = self.busy.is_some();
        let config_path = snapshot.config_path.clone();
        let config_text = snapshot.config_text.clone();
        let config_files = snapshot.config_files.clone();
        let settings = snapshot.settings.clone();

        let path_exists = config_path.is_some();
        let copy_path = config_path.clone();
        let open_path = config_path.clone();
        let header_path_display = config_path
            .as_deref()
            .map(|p| p.replace('\\', "/"))
            .unwrap_or_else(|| "未找到配置文件".to_string());
        let header_path_click = config_path.clone();
        let header_path_el = div()
            .id("config-header-path")
            .min_w(px(0.))
            .font_family(theme::FONT_MONO)
            .text_size(px(10.))
            .text_color(theme::text_muted())
            .whitespace_nowrap()
            .overflow_hidden()
            .text_ellipsis()
            .when_some(header_path_click, |el, path| {
                el.cursor_pointer()
                    .hover(|style| style.text_color(theme::mint_deep()))
                    .on_click(on_click_view(cx, move |this, cx| {
                        this.open_location(&path, cx);
                    }))
            })
            .child(header_path_display);

        let header = page_header(
            "配置",
            Page::Config.subtitle(),
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(widgets::refresh_button(
                    "config-refresh",
                    refreshing,
                    !refreshing && !busy,
                    36.,
                    on_click_view(cx, |this, cx| {
                        this.refresh(cx);
                    }),
                ))
                .child(
                    soft_button("config-copy-path", "复制路径", Some("copy"), path_exists)
                        .on_click(on_click_view(cx, move |this, cx| {
                            if let Some(path) = copy_path.clone() {
                                this.copy_text(path, "全局配置文件的完整路径", cx);
                            }
                        })),
                )
                .child(
                    primary_button(
                        "config-open-editor",
                        "在编辑器中打开",
                        Some("external-link"),
                        path_exists,
                    )
                    .on_click(on_click_view(cx, move |this, cx| {
                        if let Some(path) = open_path.clone() {
                            this.open_in_editor(&path, cx);
                        }
                    })),
                ),
        );

        // ------------------------------------------------------------------
        // Code preview
        // ------------------------------------------------------------------
        let code_lines: Vec<AnyElement> = if config_text.trim().is_empty() {
            vec![
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(8.))
                    .py(px(70.))
                    .child(icon("file-code", 26., rgb(0x50655C)))
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(0xC9D6CF))
                            .child("全局配置文件还是空的"),
                    )
                    .into_any_element(),
            ]
        } else {
            config_text
                .lines()
                .take(500)
                .enumerate()
                .map(|(index, line)| render_code_line(index + 1, line))
                .collect()
        };

        let line_count = config_text.lines().count();
        // 默认固定高度加高到 350px = 配置来源 168 + 间距 14 + 生效中的设置 168，
        // 与右侧栏等高；内容超出时由 config-code-scroll 内部滚动。
        const CONFIG_SIDE_CARD_HEIGHT: f32 = 168.0;
        const CONFIG_CODE_BLOCK_HEIGHT: f32 = 350.0;
        let code_card = card()
            .w_full()
            .h(px(CONFIG_CODE_BLOCK_HEIGHT))
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .px(px(18.))
                    .py(px(14.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .min_w(px(0.))
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .justify_center()
                                    .size(px(34.))
                                    .rounded(px(10.))
                                    .bg(theme::mint_soft())
                                    .child(icon("file-code", 16., theme::mint_deep())),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .min_w(px(0.))
                                    .child(
                                        div()
                                            .text_size(px(13.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(theme::text())
                                            .child("全局配置文件"),
                                    )
                                    .child(header_path_el),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(px(6.))
                            .child(badge(
                                format!("{line_count} 行"),
                                theme::text_secondary(),
                                theme::surface_alt(),
                                false,
                            ))
                            .child(badge("TOML", theme::mint_deep(), theme::mint_soft(), false)),
                    ),
            )
            .child(widgets::hairline())
            .child(
                div()
                    .id("config-code-scroll")
                    .w_full()
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scrollbar()
                    .bg(theme::terminal_bg())
                    .rounded_bl(px(18.))
                    .rounded_br(px(18.))
                    .py(px(12.))
                    .children(code_lines),
            );

        let left_col = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .child(code_card);

        // ------------------------------------------------------------------
        // Right rail: sources + settings
        // ------------------------------------------------------------------
        let mut source_rows: Vec<AnyElement> = Vec::new();
        for file in &config_files {
            let is_global = file.is_global;
            let file_click = file.path.clone();
            let tools_text = if file.tools.is_empty() {
                "未声明工具".to_string()
            } else {
                format!("声明工具：{}", file.tools.join("、"))
            };
            source_rows.push(
                div()
                    .flex()
                    .items_start()
                    .gap(px(9.))
                    .child(div().mt(px(1.)).flex_none().child(icon(
                        if is_global {
                            "file-code"
                        } else {
                            "folder-open"
                        },
                        15.,
                        if is_global {
                            theme::mint_deep()
                        } else {
                            theme::text_muted()
                        },
                    )))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.))
                            .flex_1()
                            .min_w(px(0.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .when(is_global, |el| {
                                        el.child(badge(
                                            "全局",
                                            theme::mint_deep(),
                                            theme::mint_soft(),
                                            false,
                                        ))
                                    })
                                    .when(!is_global, |el| {
                                        el.child(badge(
                                            "其他",
                                            theme::text_secondary(),
                                            theme::surface_alt(),
                                            false,
                                        ))
                                    })
                                    .child(
                                        div()
                                            .id(format!("config-source-path-{file_click}"))
                                            .min_w(px(0.))
                                            .font_family(theme::FONT_MONO)
                                            .text_size(px(10.5))
                                            .text_color(theme::text_secondary())
                                            .whitespace_nowrap()
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .cursor_pointer()
                                            .hover(|style| style.text_color(theme::mint_deep()))
                                            .on_click(on_click_view(cx, move |this, cx| {
                                                this.open_location(&file_click.clone(), cx);
                                            }))
                                            .child(mise::short_path(&file.path, 36)),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(theme::text_muted())
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .child(tools_text),
                            ),
                    )
                    .into_any_element(),
            );
        }

        let sources_card = card()
            .w_full()
            .h(px(CONFIG_SIDE_CARD_HEIGHT))
            .p(px(18.))
            .flex()
            .flex_col()
            .gap(px(13.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::text())
                            .child("配置来源"),
                    )
                    .child(badge(
                        config_files.len().to_string(),
                        theme::text_secondary(),
                        theme::surface_alt(),
                        false,
                    )),
            )
            .when(source_rows.is_empty(), |el| {
                el.child(
                    div()
                        .text_size(px(11.5))
                        .text_color(theme::text_muted())
                        .child("没有发现任何 mise 配置文件。"),
                )
            })
            .children(source_rows);

        let mut setting_rows: Vec<AnyElement> = Vec::new();
        for (key, value) in &settings {
            setting_rows.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .font_family(theme::FONT_MONO)
                            .text_size(px(10.5))
                            .text_color(theme::text_secondary())
                            .child(key.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::text())
                            .child(mise::truncate_chars(value, 70)),
                    )
                    .into_any_element(),
            );
        }

        let settings_card = card()
            .w_full()
            .h(px(CONFIG_SIDE_CARD_HEIGHT))
            .p(px(18.))
            .flex()
            .flex_col()
            .gap(px(12.))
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
                            .child(icon("sliders-horizontal", 15., theme::text_muted()))
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme::text())
                                    .child("生效中的设置"),
                            ),
                    )
                    .child(
                        div()
                            .font_family(theme::FONT_MONO)
                            .text_size(px(10.5))
                            .text_color(theme::text_muted())
                            .child(format!("{} 项", settings.len())),
                    ),
            )
            .when(setting_rows.is_empty(), |el| {
                el.child(
                    div()
                        .text_size(px(11.5))
                        .text_color(theme::text_muted())
                        .child("没有额外的 [settings] 配置，mise 正在使用默认值。"),
                )
            })
            .when(!setting_rows.is_empty(), |el| {
                el.child(div().flex().flex_col().gap(px(10.)).children(setting_rows))
            });

        let right_rail = div()
            .flex()
            .flex_none()
            .w(px(340.))
            .flex_col()
            .gap(px(14.))
            .child(sources_card)
            .child(settings_card);

        div()
            .id("config-scroll")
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
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(18.))
                            .w_full()
                            .child(left_col)
                            .child(right_rail),
                    ),
            )
            .into_any_element()
    }
}

fn render_code_line(number: usize, line: &str) -> AnyElement {
    let trimmed = line.trim_start();
    let number_el = div()
        .flex_none()
        .w(px(46.))
        .pr(px(14.))
        .text_right()
        .font_family(theme::FONT_MONO)
        .text_size(px(11.))
        .text_color(rgb(0x4A5D55))
        .child(number.to_string());

    let row = div()
        .flex()
        .items_start()
        .w_full()
        .h(px(23.))
        .pr(px(14.))
        .font_family(theme::FONT_MONO)
        .text_size(px(12.))
        .line_height(px(23.))
        .child(number_el);

    if trimmed.is_empty() {
        return row
            .child(div().text_color(rgb(0x50635A)).child(" "))
            .into_any_element();
    }

    let content = if trimmed.starts_with('#') {
        row.child(div().text_color(rgb(0x6C8178)).child(line.to_string()))
    } else if trimmed.starts_with('[') && trimmed.ends_with(']') {
        row.child(
            div()
                .text_color(rgb(0xBEE88B))
                .font_weight(FontWeight::MEDIUM)
                .child(line.to_string()),
        )
    } else if let Some((key, value)) = line.split_once('=') {
        row.child(
            div()
                .flex()
                .text_color(rgb(0x8FC5F2))
                .child(key.to_string()),
        )
        .child(div().text_color(rgb(0x6E837A)).child("="))
        .child(div().text_color(rgb(0xF0C98E)).child(value.to_string()))
    } else {
        row.child(div().text_color(rgb(0xD5E0DA)).child(line.to_string()))
    };
    content.into_any_element()
}
