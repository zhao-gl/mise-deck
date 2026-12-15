use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb,
};

use gpui::component::Sizable;
use gpui::component::input::Input;
use gpui::component::list::ListItem;

use crate::app::{AppView, CONTENT_PADDING, Page, on_click_view, recommended_names};
use crate::mise::{self, RegistryEntry};
use crate::pages::page_header;
use crate::theme;
use crate::widgets::{
    self, active_badge, badge, card, component_icon, icon, icon_button, installed_badge,
    mint_button, soft_button, tool_badge,
};

impl AppView {
    pub(crate) fn render_discover(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let query = self.discover_query.read(cx).value().trim().to_lowercase();
        let version_query = self.version_query.read(cx).value().trim().to_lowercase();

        let busy = self.busy.is_some();
        let registry_loading = self.registry_loading;
        let registry_error = self.registry_error.clone();
        let registry_total = self.registry.len();
        let selected_registry = self.selected_registry.clone();

        let results: Vec<RegistryEntry> = if query.is_empty() {
            recommended_names()
                .iter()
                .filter_map(|name| self.registry.iter().find(|e| e.name == *name).cloned())
                .collect()
        } else {
            let mut matches: Vec<&RegistryEntry> = self
                .registry
                .iter()
                .filter(|e| e.name.to_lowercase().contains(&query))
                .collect();
            matches.sort_by_key(|e| {
                let lower = e.name.to_lowercase();
                if lower == query {
                    0
                } else if lower.starts_with(&query) {
                    1
                } else {
                    2
                }
            });
            matches.into_iter().take(60).cloned().collect()
        };

        let header = page_header(
            "版本库",
            Page::Discover.subtitle(),
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .when(registry_total > 0, |el| {
                    el.child(badge(
                        format!("{registry_total} 个工具"),
                        theme::text_secondary(),
                        rgb(0xECE8DE),
                        false,
                    ))
                })
                .child(
                    icon_button(
                        "discover-reload-registry",
                        "rotate-ccw",
                        theme::text_secondary(),
                        !registry_loading,
                        36.,
                    )
                    .on_click(on_click_view(cx, |this, cx| {
                        this.reload_registry(cx);
                    })),
                ),
        );

        // ------------------------------------------------------------------
        // Search bar
        // ------------------------------------------------------------------
        let search_bar = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .w_full()
            .mb(px(16.))
            .child(
                div().flex_1().min_w(px(0.)).child(
                    Input::new(&self.discover_query)
                        .prefix(component_icon("icons/search.svg", 17., theme::text_muted()))
                        .cleanable(true)
                        .large(),
                ),
            );

        // ------------------------------------------------------------------
        // Results panel (left)
        // ------------------------------------------------------------------
        let list_body: AnyElement = if let Some(error) = registry_error.clone() {
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(10.))
                .py(px(48.))
                .px(px(24.))
                .child(icon("circle-alert", 24., theme::danger()))
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text())
                        .child("读取工具注册表失败"),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(theme::text_secondary())
                        .text_center()
                        .child(mise::truncate_chars(&error, 150)),
                )
                .child(
                    soft_button(
                        "discover-retry-registry",
                        "重新加载",
                        Some("rotate-ccw"),
                        true,
                    )
                    .on_click(on_click_view(cx, |this, cx| {
                        this.reload_registry(cx);
                    })),
                )
                .into_any_element()
        } else if registry_loading && registry_total == 0 {
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(10.))
                .py(px(48.))
                .child(widgets::spinner(22., theme::mint_deep()))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(theme::text_secondary())
                        .child("正在读取 mise 注册表…"),
                )
                .into_any_element()
        } else if results.is_empty() {
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .py(px(48.))
                .px(px(24.))
                .child(icon("search", 24., theme::text_muted()))
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text())
                        .child("没有找到匹配的工具"),
                )
                .into_any_element()
        } else {
            let mut rows: Vec<AnyElement> = Vec::new();
            for entry in &results {
                let selected = selected_registry.as_deref() == Some(entry.name.as_str());
                let installed = self
                    .snapshot
                    .as_ref()
                    .and_then(|s| s.group(&entry.name))
                    .is_some_and(|g| g.installed_count > 0);
                let name = entry.name.clone();
                let click_name = name.clone();
                let backend_text = if entry.backends.len() > 1 {
                    format!("{}  +{}", entry.backends[0], entry.backends.len() - 1)
                } else {
                    entry.backend_label()
                };

                rows.push(
                    // Same 64px row + ListItem chrome as the Tools page.
                    ListItem::new(format!("discover-item-{name}"))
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
                            this.select_discover_tool(click_name.clone(), cx);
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
                                                .text_size(px(10.))
                                                .line_height(px(14.))
                                                .text_color(theme::text_muted())
                                                .whitespace_nowrap()
                                                .overflow_hidden()
                                                .text_ellipsis()
                                                .child(backend_text),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_none()
                                        .items_center()
                                        .gap(px(8.))
                                        .when(installed, |el| el.child(installed_badge()))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(3.))
                                                .text_size(px(10.5))
                                                .line_height(px(14.))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(if selected {
                                                    theme::mint_deep()
                                                } else {
                                                    theme::text_muted()
                                                })
                                                .child("查看版本")
                                                .child(icon(
                                                    "chevron-right",
                                                    12.,
                                                    if selected {
                                                        theme::mint_deep()
                                                    } else {
                                                        theme::text_muted()
                                                    },
                                                )),
                                        ),
                                ),
                        )
                        .into_any_element(),
                );
            }
            div()
                .flex()
                .flex_col()
                .gap(px(widgets::LIST_ROW_GAP))
                .px(px(8.))
                .pb(px(10.))
                .children(rows)
                .into_any_element()
        };

        let results_title = if query.is_empty() {
            "推荐工具"
        } else {
            "搜索结果"
        };
        let results_note = if query.is_empty() {
            String::new()
        } else {
            "最多显示 60 个".to_string()
        };

        let left_panel = card()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .overflow_hidden()
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(18.))
                    .pt(px(15.))
                    .pb(px(11.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme::text())
                                    .child(results_title),
                            )
                            .child(badge(
                                results.len().to_string(),
                                theme::text_secondary(),
                                theme::surface_alt(),
                                false,
                            ))
                            .when(registry_loading, |el| {
                                el.child(widgets::spinner(14., theme::mint_deep()))
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(theme::text_muted())
                            .child(results_note),
                    ),
            )
            .child(
                div()
                    .id("discover-results-scroll")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .child(list_body),
            );

        // ------------------------------------------------------------------
        // Detail panel (right)
        // ------------------------------------------------------------------
        let detail: AnyElement = if let Some(entry) = selected_registry
            .as_deref()
            .and_then(|name| self.registry.iter().find(|e| e.name == name))
        {
            let group = self.snapshot.as_ref().and_then(|s| s.group(&entry.name));
            let active_version = group.and_then(|g| g.active_version.clone());
            let installed_count = group.map(|g| g.installed_count).unwrap_or(0);
            let tool = entry.name.clone();

            let mut backend_badges: Vec<AnyElement> = Vec::new();
            if let Some(first_backend) = entry.backends.first() {
                backend_badges.push(
                    badge(
                        first_backend.clone(),
                        theme::text_secondary(),
                        theme::surface_alt(),
                        false,
                    )
                    .into_any_element(),
                );
            }
            if entry.backends.len() > 1 {
                backend_badges.push(
                    badge(
                        format!("+{}", entry.backends.len() - 1),
                        theme::text_secondary(),
                        theme::surface_alt(),
                        false,
                    )
                    .into_any_element(),
                );
            }

            let header_block = div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .p(px(18.))
                .flex_none()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(tool_badge(&tool, 48.))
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
                                        .gap(px(8.))
                                        .child(
                                            div()
                                                .font_family(theme::FONT_DISPLAY)
                                                .text_size(px(21.))
                                                .line_height(px(26.))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(theme::text())
                                                .child(tool.clone()),
                                        )
                                        .when(installed_count > 0, |el| {
                                            el.child(badge(
                                                format!("已装 {installed_count}"),
                                                theme::mint_deep(),
                                                theme::mint_soft(),
                                                false,
                                            ))
                                        }),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(5.))
                                        .min_w(px(0.))
                                        .overflow_hidden()
                                        .children(backend_badges),
                                ),
                        ),
                )
                .child(
                    // Version search: filters the remote version list live
                    // and Enter re-runs the search; it never installs directly.
                    div().w_full().child(
                        Input::new(&self.version_query)
                            .prefix(component_icon("icons/search.svg", 16., theme::text_muted()))
                            .cleanable(true)
                            .large(),
                    ),
                );

            let remote_total = self.remote_total;
            let remote_loading = self.remote_loading;
            let remote_error = self.remote_error.clone();
            let all_versions = self.remote_versions.clone();
            let matched_total = if version_query.is_empty() {
                all_versions.len()
            } else {
                all_versions
                    .iter()
                    .filter(|version| version.to_lowercase().contains(&version_query))
                    .count()
            };
            let remote_versions: Vec<String> = if version_query.is_empty() {
                all_versions
                    .into_iter()
                    .take(mise::MAX_REMOTE_VERSIONS)
                    .collect()
            } else {
                all_versions
                    .into_iter()
                    .filter(|version| version.to_lowercase().contains(&version_query))
                    .take(mise::MAX_REMOTE_VERSIONS)
                    .collect()
            };

            let list_header = div()
                .flex()
                .flex_none()
                .items_center()
                .justify_between()
                .px(px(18.))
                .pb(px(8.))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::text())
                        .child("可用版本"),
                )
                .child(
                    div()
                        .font_family(theme::FONT_MONO)
                        .text_size(px(10.))
                        .text_color(theme::text_muted())
                        .child(if remote_loading {
                            "获取中…".to_string()
                        } else if remote_total > 0 {
                            if version_query.is_empty() {
                                format!("最新 {} / 共 {}", remote_versions.len(), remote_total)
                            } else {
                                format!("匹配 {} / 共 {}", matched_total, remote_total)
                            }
                        } else {
                            String::new()
                        }),
                );

            let versions_body: AnyElement = if remote_loading {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(10.))
                    .py(px(46.))
                    .child(widgets::spinner(22., theme::mint_deep()))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme::text_secondary())
                            .child(format!("正在获取 {tool} 的远程版本…")),
                    )
                    .into_any_element()
            } else if let Some(error) = remote_error {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(7.))
                    .mx(px(16.))
                    .my(px(12.))
                    .p(px(14.))
                    .rounded(px(12.))
                    .bg(theme::warn_soft())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.))
                            .child(icon("circle-alert", 15., theme::warn()))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child("获取版本列表失败"),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(theme::text_secondary())
                            .child(mise::truncate_chars(&error, 180)),
                    )
                    .into_any_element()
            } else if remote_versions.is_empty() {
                let no_match = !version_query.is_empty();
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(7.))
                    .py(px(42.))
                    .child(icon(
                        if no_match { "search" } else { "package" },
                        22.,
                        theme::text_muted(),
                    ))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child(if no_match {
                                "没有匹配的版本"
                            } else {
                                "没有可列出的远程版本"
                            }),
                    )
                    .into_any_element()
            } else {
                let mut rows: Vec<AnyElement> = Vec::new();
                for version in &remote_versions {
                    let installed = group.is_some_and(|g| g.has_installed(version));
                    let is_active = active_version.as_deref() == Some(version.as_str());
                    let version_click = version.clone();
                    let tool_click = tool.clone();

                    let action: AnyElement = if is_active {
                        active_badge().into_any_element()
                    } else if installed {
                        mint_button(
                            format!("discover-activate-{tool}-{version}"),
                            "设为全局",
                            Some("check"),
                            !busy,
                            28.,
                            9.,
                        )
                        .on_click(on_click_view(cx, move |this, cx| {
                            this.activate_version(&tool_click, &version_click, cx);
                        }))
                        .into_any_element()
                    } else {
                        let tool_click = tool.clone();
                        let version_click = version.clone();
                        soft_button_small(
                            format!("discover-install-{tool}-{version}"),
                            "安装",
                            !busy,
                        )
                        .on_click(on_click_view(cx, move |this, cx| {
                            this.request_install(&tool_click, &version_click, cx);
                        }))
                        .into_any_element()
                    };

                    rows.push(
                        div()
                            .id(format!("remote-version-{tool}-{version}"))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .h(px(44.))
                            .px(px(11.))
                            .rounded(px(10.))
                            .hover(|s| s.bg(theme::hover_surface()))
                            .child(
                                div()
                                    .font_family(theme::FONT_MONO)
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(if is_active {
                                        theme::mint_deep()
                                    } else {
                                        theme::text()
                                    })
                                    .flex_1()
                                    .min_w(px(0.))
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .child(version.clone()),
                            )
                            .child(div().flex_none().child(action))
                            .into_any_element(),
                    );
                }

                div()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .px(px(8.))
                    .pb(px(8.))
                    .children(rows)
                    .into_any_element()
            };

            card()
                .flex()
                .flex_col()
                .flex_none()
                .w(px(392.))
                .h_full()
                .overflow_hidden()
                .child(header_block)
                .child(widgets::hairline())
                .child(list_header)
                .child(
                    div()
                        .id("discover-versions-scroll")
                        .flex_1()
                        .min_h(px(0.))
                        .overflow_y_scroll()
                        .child(versions_body),
                )
                .into_any_element()
        } else {
            card()
                .flex()
                .flex_col()
                .flex_none()
                .w(px(392.))
                .h_full()
                .items_center()
                .justify_center()
                .gap(px(11.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(56.))
                        .rounded(px(18.))
                        .bg(theme::surface_alt())
                        .child(icon("compass", 25., theme::text_muted())),
                )
                .child(
                    div()
                        .text_size(px(14.5))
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
            .child(search_bar)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h(px(0.))
                    .gap(px(16.))
                    .w_full()
                    .child(left_panel)
                    .child(detail),
            )
            .into_any_element()
    }
}

fn soft_button_small(
    id: impl Into<gpui::ElementId>,
    label: impl Into<gpui::SharedString>,
    enabled: bool,
) -> gpui::component::button::Button {
    widgets::soft_button_sized(id, label, None, enabled, 28., 11.)
}
