use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb,
};

use gpui::component::input::Input;
use gpui::component::list::ListItem;

use crate::app::{AppView, CONTENT_PADDING, Page, format_tool_source, on_click_view};
use crate::mise::{self, ToolGroup};
use crate::pages::page_header;
use crate::theme;
use crate::widgets::{
    self, active_badge, badge, card, component_icon, danger_button, icon, mint_button,
    primary_button, soft_button, tool_badge,
};

impl AppView {
    pub(crate) fn render_tools(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(snapshot) = self.snapshot.as_ref() else {
            return div().into_any_element();
        };

        let busy = self.busy.is_some();
        let refreshing = self.refreshing;
        let query = self.tool_filter.read(cx).value().trim().to_lowercase();
        let selected = self.selected_tool.clone();
        let installed_groups: Vec<&ToolGroup> = snapshot
            .tools
            .iter()
            .filter(|g| g.installed_count > 0)
            .collect();
        let filtered: Vec<&ToolGroup> = installed_groups
            .iter()
            .copied()
            .filter(|g| query.is_empty() || g.name.to_lowercase().contains(&query))
            .collect();
        let installed_total = installed_groups.len();

        let header = page_header(
            "工具",
            Page::Tools.subtitle(),
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(widgets::refresh_button(
                    "tools-refresh",
                    refreshing,
                    !refreshing && !busy,
                    36.,
                    on_click_view(cx, |this, cx| {
                        this.refresh(cx);
                    }),
                ))
                .child(
                    soft_button("tools-browse", "浏览版本库", Some("compass-bold"), true).on_click(
                        on_click_view(cx, |this, cx| {
                            this.navigate(Page::Discover, cx);
                        }),
                    ),
                ),
        );

        // ------------------------------------------------------------------
        // Left: installed tools
        // ------------------------------------------------------------------
        let mut list_items: Vec<AnyElement> = Vec::new();
        for group in &filtered {
            let is_selected = selected.as_deref() == Some(group.name.as_str());
            list_items.push(tool_list_item(group, is_selected, cx));
        }

        let list_body: AnyElement = if list_items.is_empty() {
            let has_any = installed_total > 0;
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(9.))
                .py(px(34.))
                .px(px(16.))
                .child(icon("search", 22., theme::text_muted()))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text())
                        .child(if has_any {
                            "没有匹配的工具"
                        } else {
                            "还没有安装任何工具"
                        }),
                )
                .when(!has_any, |el| {
                    el.child(
                        primary_button(
                            "tools-empty-discover",
                            "前往版本库",
                            Some("compass-bold"),
                            true,
                        )
                        .on_click(on_click_view(cx, |this, cx| {
                            this.navigate(Page::Discover, cx);
                        })),
                    )
                })
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(widgets::LIST_ROW_GAP))
                .px(px(8.))
                .pb(px(10.))
                .children(list_items)
                .into_any_element()
        };

        let left_panel = card()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(292.))
            .h_full()
            .overflow_hidden()
            .child(
                div()
                    .flex_none()
                    .p(px(14.))
                    .pb(px(10.))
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
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme::text())
                                    .child("已安装工具"),
                            )
                            .child(badge(
                                installed_total.to_string(),
                                theme::text_secondary(),
                                theme::surface_alt(),
                                false,
                            )),
                    )
                    .child(
                        Input::new(&self.tool_filter)
                            .prefix(component_icon("icons/search.svg", 15., theme::text_muted()))
                            .cleanable(true),
                    ),
            )
            .child(
                div()
                    .id("tools-list-scroll")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .child(list_body),
            );

        // ------------------------------------------------------------------
        // Right: selected tool detail
        // ------------------------------------------------------------------
        let detail: AnyElement =
            if let Some(group) = selected.as_deref().and_then(|name| snapshot.group(name)) {
                render_detail(group, snapshot, busy, cx)
            } else {
                card()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(58.))
                            .rounded(px(18.))
                            .bg(theme::surface_alt())
                            .child(icon("package", 26., theme::text_muted())),
                    )
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::text())
                            .child("选择一个工具查看版本"),
                    )
                    .into_any_element()
            };

        div()
            .size_full()
            .flex()
            .flex_col()
            .px(px(CONTENT_PADDING))
            .pt(px(10.))
            .pb(px(22.))
            .child(header)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h(px(0.))
                    .gap(px(16.))
                    .w_full()
                    .child(left_panel)
                    .child(
                        div()
                            .id("tool-detail-scroll")
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .h_full()
                            .overflow_y_scroll()
                            .child(detail),
                    ),
            )
            .into_any_element()
    }
}

fn tool_list_item(group: &ToolGroup, selected: bool, cx: &mut Context<AppView>) -> AnyElement {
    let name = group.name.clone();
    let click_name = name.clone();
    let active = group.active_version.is_some();
    let subtitle = match &group.active_version {
        Some(version) => version.clone(),
        None => "未全局启用".to_string(),
    };

    // GPUI Kit `ListItem` gives hover / selected / accessibility handling; the
    // explicit height matches Discover's list so both left columns share the
    // same 64px rhythm.
    ListItem::new(format!("tool-item-{name}"))
        .w_full()
        .h(px(widgets::LIST_ROW_HEIGHT))
        .px(px(10.))
        .py(px(0.))
        .rounded(px(12.))
        .border_1()
        .border_color(if selected {
            theme::alpha(0x1FA56C, 0.45)
        } else {
            theme::alpha(0xFFFFFF, 0.0)
        })
        .cursor_pointer()
        .selected(selected)
        .on_click(on_click_view(cx, move |this, cx| {
            this.select_tool(click_name.clone(), cx);
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(11.))
                .w_full()
                .child(tool_badge(&name, 36.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .flex_1()
                        .min_w(px(0.))
                        .child(
                            div()
                                .text_size(px(13.5))
                                .line_height(px(18.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::text())
                                .child(name.clone()),
                        )
                        .child(
                            div()
                                .font_family(theme::FONT_MONO)
                                .text_size(px(10.5))
                                .line_height(px(14.))
                                .text_color(if active {
                                    theme::text_secondary()
                                } else {
                                    rgb(0xB58A55)
                                })
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(subtitle),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_end()
                        .gap(px(6.))
                        .flex_none()
                        .child(
                            div()
                                .font_family(theme::FONT_MONO)
                                .text_size(px(9.5))
                                .line_height(px(12.))
                                .text_color(theme::text_muted())
                                .child(format!("{} 个版本", group.installed_count)),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.))
                                .text_size(px(10.))
                                .line_height(px(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(if active {
                                    theme::mint_deep()
                                } else {
                                    theme::text_muted()
                                })
                                .child(div().size(px(5.)).rounded_full().bg(if active {
                                    theme::mint()
                                } else {
                                    rgb(0xCFC9BD)
                                }))
                                .child(if active { "启用中" } else { "未启用" }),
                        ),
                ),
        )
        .into_any_element()
}

fn render_detail(
    group: &ToolGroup,
    snapshot: &mise::Snapshot,
    busy: bool,
    cx: &mut Context<AppView>,
) -> AnyElement {
    let name = group.name.clone();
    let active_version = group.active_version.clone();
    let source_label = format_tool_source(snapshot, group);
    let source_full = group.source.clone();
    let source_path = group
        .source
        .as_deref()
        .map(|p| mise::short_path(p, 58))
        .unwrap_or_else(|| "尚未写入配置文件".to_string());
    let install_path = group
        .versions
        .iter()
        .find(|v| v.active && v.installed)
        .or_else(|| group.versions.iter().find(|v| v.installed))
        .and_then(|v| v.install_path.clone());
    let install_path_display = install_path
        .as_deref()
        .map(|p| mise::short_path(p, 58))
        .unwrap_or_else(|| "尚未安装版本".to_string());
    let outdated = snapshot.outdated_for(&group.name).cloned();

    let source_text = div()
        .id("tool-source-path")
        .min_w(px(0.))
        .text_size(px(11.))
        .text_color(theme::text_secondary())
        .whitespace_nowrap()
        .overflow_hidden()
        .text_ellipsis()
        .when_some(source_full.clone(), |el, full| {
            el.cursor_pointer()
                .hover(|style| style.text_color(theme::mint_deep()))
                .on_click(on_click_view(cx, move |this, cx| {
                    this.open_location(&full, cx);
                }))
        })
        .child(format!("{source_label} · {source_path}"));

    let install_text = div()
        .id("tool-install-path")
        .min_w(px(0.))
        .text_size(px(11.))
        .text_color(theme::text_secondary())
        .whitespace_nowrap()
        .overflow_hidden()
        .text_ellipsis()
        .when_some(install_path.clone(), |el, full| {
            el.cursor_pointer()
                .hover(|style| style.text_color(theme::mint_deep()))
                .on_click(on_click_view(cx, move |this, cx| {
                    this.open_location(&full, cx);
                }))
        })
        .child(format!("安装路径 · {install_path_display}"));

    // ------------------------------------------------------------------
    // Header card
    // ------------------------------------------------------------------
    let upgrade_button = outdated.as_ref().map(|info| {
        let tool = name.clone();
        mint_button(
            format!("tool-upgrade-{name}"),
            format!("升级至 {}", mise::truncate_chars(&info.latest, 14)),
            Some("arrow-up"),
            !busy,
            36.,
            13.,
        )
        .on_click(on_click_view(cx, move |this, cx| {
            this.upgrade_tool(&tool, cx);
        }))
    });

    let mut corner_marks = Vec::new();
    corner_marks.push(
        div()
            .absolute()
            .right(px(-28.))
            .top(px(-34.))
            .size(px(122.))
            .rounded_full()
            .border_1()
            .border_color(rgb(0xE8F3EC))
            .into_any_element(),
    );
    corner_marks.push(
        div()
            .absolute()
            .right(px(22.))
            .top(px(16.))
            .size(px(34.))
            .rounded_full()
            .bg(rgb(0xF0F7F2))
            .into_any_element(),
    );

    let header_card = card()
        .relative()
        .overflow_hidden()
        .w_full()
        .p(px(22.))
        .flex()
        .items_center()
        .gap(px(16.))
        .children(corner_marks)
        .child(tool_badge(&name, 58.))
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .gap(px(5.))
                .flex_1()
                .min_w(px(0.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(9.))
                        .child(
                            div()
                                .font_family(theme::FONT_DISPLAY)
                                .text_size(px(24.))
                                .line_height(px(30.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme::text())
                                .child(name.clone()),
                        )
                        .when(active_version.is_some(), |el| el.child(active_badge()))
                        .when(outdated.is_some(), |el| el.child(widgets::update_badge())),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .min_w(px(0.))
                        .child(icon("file-code", 12., theme::text_muted()))
                        .child(source_text),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .min_w(px(0.))
                        .child(icon("folder-open", 12., theme::text_muted()))
                        .child(install_text),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .text_size(px(11.5))
                        .text_color(theme::text_muted())
                        .child(format!("{} 个已安装版本", group.installed_count))
                        .child(widgets::dot_separator())
                        .child(if group.total_bytes > 0 {
                            format!("占用 {}", mise::format_bytes(group.total_bytes))
                        } else {
                            "占用未统计".to_string()
                        }),
                ),
        )
        .child(
            div()
                .relative()
                .flex()
                .items_center()
                .gap(px(8.))
                .flex_none()
                .child(
                    soft_button(
                        format!("tool-browse-{name}"),
                        "版本库",
                        Some("compass-bold"),
                        true,
                    )
                    .on_click(on_click_view(cx, {
                        let name = name.clone();
                        move |this, cx| {
                            this.open_discover_tool(name.clone(), cx);
                        }
                    })),
                )
                .children(upgrade_button),
        );

    // ------------------------------------------------------------------
    // Installed versions
    // ------------------------------------------------------------------
    let mut version_rows: Vec<AnyElement> = Vec::new();
    for version in &group.versions {
        let is_active = version.active;
        let is_latest =
            group.latest_installed.as_deref() == Some(version.version.as_str()) && !is_active;

        let mut tags: Vec<AnyElement> = Vec::new();
        if is_active {
            tags.push(active_badge().into_any_element());
        }
        if is_latest && group.installed_count > 1 {
            tags.push(
                badge(
                    "最新安装",
                    theme::text_secondary(),
                    theme::surface_alt(),
                    false,
                )
                .into_any_element(),
            );
        }
        if !version.installed {
            tags.push(badge("未安装", theme::warn(), theme::warn_soft(), false).into_any_element());
        }

        let mut actions: Vec<AnyElement> = Vec::new();
        if version.installed {
            if !is_active {
                let tool = name.clone();
                let ver = version.version.clone();
                actions.push(
                    mint_button(
                        format!("activate-{name}-{}", version.version),
                        "设为全局",
                        Some("check"),
                        !busy,
                        32.,
                        11.,
                    )
                    .on_click(on_click_view(cx, move |this, cx| {
                        this.activate_version(&tool, &ver, cx);
                    }))
                    .into_any_element(),
                );
            }
            let tool = name.clone();
            let ver = version.version.clone();
            actions.push(
                danger_button(
                    format!("uninstall-{name}-{}", version.version),
                    "卸载",
                    Some("trash-2"),
                    !busy,
                    32.,
                    10.,
                )
                .on_click(on_click_view(cx, move |this, cx| {
                    this.request_uninstall(&tool, &ver, cx);
                }))
                .into_any_element(),
            );
        } else {
            let tool = name.clone();
            let ver = version.version.clone();
            actions.push(
                primary_button(
                    format!("install-missing-{name}-{}", version.version),
                    "安装",
                    Some("download"),
                    !busy,
                )
                .on_click(on_click_view(cx, move |this, cx| {
                    this.request_install(&tool, &ver, cx);
                }))
                .into_any_element(),
            );
        }

        let row = div()
            .id(format!("version-row-{name}-{}", version.version))
            .flex()
            .items_center()
            .gap(px(12.))
            .h(px(64.))
            .px(px(16.))
            .rounded(px(14.))
            .border_1()
            .border_color(if is_active {
                theme::alpha(0x1FA56C, 0.45)
            } else {
                theme::border()
            })
            .bg(if is_active {
                theme::mint_soft()
            } else {
                theme::surface()
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(26.))
                    .rounded(px(8.))
                    .bg(if is_active {
                        theme::mint_soft()
                    } else {
                        theme::surface_alt()
                    })
                    .child(icon(
                        if is_active {
                            "circle-check"
                        } else if version.installed {
                            "circle-dot"
                        } else {
                            "circle-alert"
                        },
                        15.,
                        if is_active {
                            theme::mint_deep()
                        } else if version.installed {
                            theme::text_muted()
                        } else {
                            theme::warn()
                        },
                    )),
            )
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
                            .gap(px(7.))
                            .child(
                                div()
                                    .font_family(theme::FONT_MONO)
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .whitespace_nowrap()
                                    .child(version.version.clone()),
                            )
                            .children(tags),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .text_size(px(10.5))
                            .text_color(theme::text_muted())
                            .child(if version.installed {
                                if version.size_bytes > 0 {
                                    format!("占用 {}", mise::format_bytes(version.size_bytes))
                                } else {
                                    "占用未统计（外部链接）".to_string()
                                }
                            } else {
                                "配置中请求，但尚未安装".to_string()
                            })
                            .when(version.requested.is_some(), |el| {
                                el.child(widgets::dot_separator()).child(format!(
                                    "配置要求 {}",
                                    version.requested.clone().unwrap_or_default()
                                ))
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(7.))
                    .children(actions),
            )
            .into_any_element();
        version_rows.push(row);
    }

    let versions_section = div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .w_full()
        .mt(px(18.))
        .child(
            div()
                .flex()
                .items_end()
                .justify_between()
                .px(px(2.))
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::text())
                        .child("已安装版本"),
                )
                .child(
                    div()
                        .font_family(theme::FONT_MONO)
                        .text_size(px(10.5))
                        .text_color(theme::text_muted())
                        .child(format!("{} 条记录", group.versions.len())),
                ),
        )
        .child(div().flex().flex_col().gap(px(8.)).children(version_rows));

    div()
        .flex()
        .flex_col()
        .w_full()
        .pb(px(12.))
        .child(header_card)
        .child(versions_section)
        .into_any_element()
}
