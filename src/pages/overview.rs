use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, Stateful, Styled, div,
    linear_color_stop, linear_gradient, prelude::*, px, rgb,
};

use crate::app::{AppView, CONTENT_PADDING, Page, format_tool_source, on_click_view};
use crate::mise::{self, ToolGroup};
use crate::pages::page_header;
use crate::theme;
use crate::widgets::{
    self, accent_button, active_badge, badge, card, icon, primary_button, text_action, tool_badge,
    update_badge,
};

impl AppView {
    pub(crate) fn render_overview(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(snapshot) = self.snapshot.as_ref() else {
            return div().into_any_element();
        };

        let refreshing = self.refreshing;
        let busy = self.busy.is_some();
        let version_count = snapshot.installed_version_count();
        let active_count = snapshot.active_tool_count();
        let total_bytes = snapshot.total_bytes();
        let updates = snapshot.outdated.clone();
        let outdated_error = snapshot.outdated_error.clone();
        let activities = self.activities.clone();

        // Header — 与其他页面同样的标题区：「概览」+ 日期 + 更新时间。
        let header = page_header(
            Page::Overview.title(),
            format!("{} · 更新于 {}", mise::greeting_date(), snapshot.checked_at),
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(widgets::refresh_button(
                    "overview-refresh",
                    refreshing,
                    !refreshing && !busy,
                    38.,
                    on_click_view(cx, |this, cx| {
                        this.refresh(cx);
                    }),
                ))
                .child(
                    primary_button("overview-discover", "发现工具", Some("plus"), true).on_click(
                        on_click_view(cx, |this, cx| {
                            this.navigate(Page::Discover, cx);
                        }),
                    ),
                ),
        );

        // Hero card
        let hero = div()
            .relative()
            .flex()
            .flex_col()
            .justify_between()
            .flex_1()
            .min_w(px(0.))
            .h(px(204.))
            .p(px(24.))
            .rounded(px(20.))
            .overflow_hidden()
            .bg(linear_gradient(
                132.,
                linear_color_stop(rgb(0x163B2E), 0.),
                linear_color_stop(rgb(0x0B231B), 1.),
            ))
            .child(
                div()
                    .absolute()
                    .right(px(-54.))
                    .top(px(-78.))
                    .size(px(238.))
                    .rounded_full()
                    .border_1()
                    .border_color(theme::alpha(theme::LIME, 0.14)),
            )
            .child(
                div()
                    .absolute()
                    .right(px(0.))
                    .top(px(-24.))
                    .size(px(130.))
                    .rounded_full()
                    .border_1()
                    .border_color(theme::alpha(theme::LIME, 0.17)),
            )
            .child(
                div()
                    .absolute()
                    .right(px(41.))
                    .top(px(17.))
                    .size(px(48.))
                    .rounded_full()
                    .bg(theme::alpha(theme::LIME, 0.13)),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .gap(px(7.))
                    .child(widgets::eyebrow(
                        "LOCAL TOOLCHAIN · 环境快照",
                        theme::lime(),
                    ))
                    .child(
                        div()
                            .text_size(px(25.))
                            .line_height(px(32.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0xF7FAF5))
                            .child("Mise本地工具链"),
                    ),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .items_end()
                    .justify_between()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .gap(px(24.))
                            .child(hero_stat(active_count.to_string(), "启用工具"))
                            .child(hero_stat(version_count.to_string(), "已安装版本"))
                            .child(hero_stat(mise::format_bytes(total_bytes), "磁盘占用")),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .id("hero-open-tools")
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .h(px(36.))
                                    .px(px(13.))
                                    .rounded(px(10.))
                                    .border_1()
                                    .border_color(theme::alpha(0xFFFFFF, 0.16))
                                    .bg(theme::alpha(0xFFFFFF, 0.07))
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(0xF0F6F2))
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme::alpha(0xFFFFFF, 0.13)))
                                    .on_click(on_click_view(cx, |this, cx| {
                                        this.navigate(Page::Tools, cx);
                                    }))
                                    .child("管理工具")
                                    .child(icon("arrow-up-right", 13., rgb(0xDCE8E1))),
                            )
                            .child(
                                accent_button("hero-install", "安装新工具", Some("plus"), true)
                                    .on_click(on_click_view(cx, |this, cx| {
                                        this.navigate(Page::Discover, cx);
                                    })),
                            ),
                    ),
            );

        // Storage card — the bar and the legend are built from the same slices
        // (top 3 tools + aggregated rest), with a dedicated palette so adjacent
        // segments stay distinguishable regardless of brand colours.
        const STORAGE_COLORS: [u32; 3] = [0x2E9E6E, 0xE0893A, 0x4C7FD0];
        const STORAGE_OTHER: u32 = 0xC3BBAD;

        let mut storage: Vec<(&ToolGroup, u64)> = snapshot
            .tools
            .iter()
            .filter(|g| g.total_bytes > 0)
            .map(|g| (g, g.total_bytes))
            .collect();
        storage.sort_by(|a, b| b.1.cmp(&a.1));
        let storage_total: u64 = storage.iter().map(|(_, bytes)| *bytes).sum();

        let mut legend_items: Vec<(String, u64, gpui::Rgba)> = storage
            .iter()
            .take(3)
            .enumerate()
            .map(|(index, (group, bytes))| (group.name.clone(), *bytes, rgb(STORAGE_COLORS[index])))
            .collect();
        if storage.len() > 3 {
            let rest: u64 = storage[3..].iter().map(|(_, bytes)| *bytes).sum();
            legend_items.push(("其他".to_string(), rest, rgb(STORAGE_OTHER)));
        }

        let segments: Vec<AnyElement> = legend_items
            .iter()
            .map(|(_, bytes, color)| {
                div()
                    .flex_grow((*bytes).max(1) as f32)
                    .min_w(px(4.))
                    .h_full()
                    .rounded(px(4.))
                    .bg(*color)
                    .into_any_element()
            })
            .collect();

        let legend_rows: Vec<AnyElement> = legend_items
            .chunks(2)
            .map(|chunk| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(16.))
                    .w_full()
                    .children(chunk.iter().map(|(name, bytes, color)| {
                        let pct = if storage_total > 0 {
                            (*bytes as f32 / storage_total as f32 * 100.).round() as u32
                        } else {
                            0
                        };
                        div()
                            .flex()
                            .flex_1()
                            .min_w(px(0.))
                            .items_center()
                            .gap(px(6.))
                            .child(div().size(px(8.)).rounded(px(3.)).bg(*color).flex_none())
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme::text())
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .child(name.clone()),
                            )
                            .child(
                                div()
                                    .font_family(theme::FONT_MONO)
                                    .text_size(px(10.5))
                                    .text_color(theme::text_secondary())
                                    .whitespace_nowrap()
                                    .child(mise::format_bytes(*bytes)),
                            )
                            .child(
                                div()
                                    .w(px(26.))
                                    .flex_none()
                                    .text_right()
                                    .font_family(theme::FONT_MONO)
                                    .text_size(px(9.5))
                                    .text_color(theme::text_muted())
                                    .whitespace_nowrap()
                                    .child(format!("{pct}%")),
                            )
                            .into_any_element()
                    }))
                    .into_any_element()
            })
            .collect();

        let legend_body: AnyElement = if legend_rows.is_empty() {
            div()
                .flex()
                .items_center()
                .h(px(40.))
                .text_size(px(11.5))
                .text_color(theme::text_muted())
                .child("暂无已安装版本")
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(9.))
                .w_full()
                .children(legend_rows)
                .into_any_element()
        };

        let storage_card = card()
            .flex_none()
            .w(px(346.))
            .h(px(204.))
            .p(px(20.))
            .flex()
            .flex_col()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(widgets::eyebrow("磁盘占用", theme::text_muted()))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .when(!storage.is_empty(), |el| {
                                        el.child(
                                            div()
                                                .font_family(theme::FONT_MONO)
                                                .text_size(px(10.))
                                                .text_color(theme::text_muted())
                                                .child(format!("{} 项", storage.len())),
                                        )
                                    })
                                    .child(icon("hard-drive", 15., theme::text_muted())),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(px(8.))
                            .child(
                                div()
                                    .font_family(theme::FONT_DISPLAY)
                                    .font_weight(FontWeight::BOLD)
                                    .text_size(px(27.))
                                    .line_height(px(32.))
                                    .text_color(theme::text())
                                    .child(mise::format_bytes(total_bytes)),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(theme::text_muted())
                                    .child("mise 数据目录"),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(11.))
                    .child(
                        div()
                            .flex()
                            .gap(px(3.))
                            .w_full()
                            .h(px(12.))
                            .when(legend_items.is_empty(), |el| {
                                el.bg(theme::surface_sunk()).rounded(px(4.))
                            })
                            .children(segments),
                    )
                    .child(legend_body),
            );

        let hero_row = div()
            .flex()
            .gap(px(16.))
            .w_full()
            .child(hero)
            .child(storage_card);

        // Active tools
        let active_tools: Vec<&ToolGroup> = snapshot.active_tools();
        let mut tiles: Vec<AnyElement> = Vec::new();
        for group in &active_tools {
            let version = group.active_version.clone().unwrap_or_default();
            let source = format_tool_source(snapshot, group);
            let has_update = snapshot.outdated_for(&group.name).is_some();
            tiles.push(
                active_tool_card(group.name.clone(), version, source, has_update, cx)
                    .into_any_element(),
            );
        }

        let add_tile = div()
            .id("overview-add-tool")
            .flex()
            .w_full()
            .min_w(px(0.))
            .h(px(98.))
            .rounded(px(16.))
            .overflow_hidden()
            .border_1()
            .border_dashed()
            .border_color(if theme::is_dark() {
                rgb(0x2F3B36)
            } else {
                rgb(0xD3CCBD)
            })
            .bg(theme::alpha(
                0xFFFFFF,
                if theme::is_dark() { 0.05 } else { 0.32 },
            ))
            .cursor_pointer()
            .hover(|s| {
                if theme::is_dark() {
                    s.bg(theme::alpha(0xFFFFFF, 0.09))
                        .border_color(rgb(0x3C5B4B))
                } else {
                    s.bg(theme::alpha(0xFFFFFF, 0.7))
                        .border_color(rgb(0xA9CDB9))
                }
            })
            .flex()
            .items_center()
            .justify_center()
            .gap(px(9.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(30.))
                    .rounded(px(9.))
                    .bg(theme::mint_soft())
                    .child(icon("plus", 15., theme::mint_deep())),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child("安装新工具"),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(theme::text_muted())
                            .child("从官方注册表发现版本"),
                    ),
            )
            .on_click(on_click_view(cx, |this, cx| {
                this.navigate(Page::Discover, cx);
            }));

        if !active_tools.is_empty() {
            tiles.push(add_tile.into_any_element());
        }

        let mut grid_rows = Vec::new();
        let mut tiles_iter = tiles.into_iter();
        while let Some(first) = tiles_iter.next() {
            let second = tiles_iter.next();
            // Each tile lives in an equal-width cell (flex-basis 0, min-width 0)
            // so content differences can never make one card wider than its
            // neighbours; a lone last tile keeps half width via a spacer cell.
            let mut row = div()
                .flex()
                .gap(px(12.))
                .w_full()
                .child(div().flex().flex_1().min_w(px(0.)).child(first));
            if let Some(second) = second {
                row = row.child(div().flex().flex_1().min_w(px(0.)).child(second));
            } else {
                row = row.child(div().flex_1().min_w(px(0.)));
            }
            grid_rows.push(row);
        }
        let active_grid = div().flex().flex_col().gap(px(12.)).children(grid_rows);

        let active_section = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mb(px(12.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .text_size(px(15.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme::text())
                                    .child("启用工具"),
                            )
                            .child(badge(
                                active_count.to_string(),
                                theme::mint_deep(),
                                theme::mint_soft(),
                                false,
                            )),
                    )
                    .child(
                        text_action(
                            "overview-manage-all",
                            "管理全部",
                            Some("chevron-right"),
                            theme::text_secondary(),
                        )
                        .on_click(on_click_view(cx, |this, cx| {
                            this.navigate(Page::Tools, cx);
                        })),
                    ),
            )
            .when(active_tools.is_empty(), |el| {
                el.child(
                    card()
                        .w_full()
                        .p(px(22.))
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .items_center()
                        .child(icon("layers", 24., theme::text_muted()))
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::text())
                                .child("还没有全局启用的工具"),
                        ),
                )
            })
            .when(!active_tools.is_empty(), |el| el.child(active_grid));

        // Updates panel
        let update_rows: Vec<AnyElement> = updates
            .iter()
            .map(|outdated| {
                let tool = outdated.tool.clone();
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(tool_badge(&outdated.tool, 36.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .flex_1()
                            .min_w(px(0.))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child(outdated.tool.clone()),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(5.))
                                    .font_family(theme::FONT_MONO)
                                    .text_size(px(10.))
                                    .text_color(theme::text_muted())
                                    .child(outdated.current.clone())
                                    .child(icon("arrow-up-right", 11., theme::text_muted()))
                                    .child(
                                        div()
                                            .text_color(theme::mint_deep())
                                            .child(outdated.latest.clone()),
                                    ),
                            ),
                    )
                    .child(
                        widgets::mint_button(
                            format!("overview-upgrade-{}", outdated.tool),
                            "升级",
                            Some("arrow-up"),
                            !busy,
                            30.,
                            10.,
                        )
                        .on_click(on_click_view(cx, move |this, cx| {
                            this.upgrade_tool(&tool, cx);
                        })),
                    )
                    .into_any_element()
            })
            .collect();

        let updates_body: AnyElement = if !updates.is_empty() {
            div()
                .flex()
                .flex_col()
                .gap(px(13.))
                .children(update_rows)
                .into_any_element()
        } else if let Some(error) = outdated_error {
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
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
                                .child("暂时无法检查更新"),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(theme::text_secondary())
                        .child(mise::truncate_chars(&error, 110)),
                )
                .into_any_element()
        } else {
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(34.))
                        .rounded(px(10.))
                        .bg(theme::mint_soft())
                        .child(icon("shield-check", 17., theme::mint_deep())),
                )
                .child(
                    div().flex().flex_col().gap(px(2.)).child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text())
                            .child("全部都是最新版本"),
                    ),
                )
                .into_any_element()
        };

        let updates_panel = card()
            .w_full()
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
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .text_size(px(14.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme::text())
                                    .child("可更新"),
                            )
                            .when(!updates.is_empty(), |el| el.child(update_badge())),
                    )
                    .child(
                        div()
                            .font_family(theme::FONT_MONO)
                            .text_size(px(10.5))
                            .text_color(theme::text_muted())
                            .child(format!("{} 项", updates.len())),
                    ),
            )
            .child(updates_body);

        // Activity panel
        let activity_rows: Vec<AnyElement> = activities
            .iter()
            .take(5)
            .map(|activity| {
                let dot_color = if activity.ok {
                    theme::mint()
                } else {
                    theme::danger()
                };
                div()
                    .flex()
                    .items_start()
                    .gap(px(9.))
                    .child(
                        div()
                            .mt(px(5.))
                            .size(px(6.))
                            .rounded_full()
                            .bg(dot_color)
                            .flex_none(),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme::text())
                                    .child(activity.title.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(theme::text_muted())
                                    .child(mise::truncate_chars(&activity.detail, 44)),
                            ),
                    )
                    .child(
                        div()
                            .font_family(theme::FONT_MONO)
                            .text_size(px(10.))
                            .text_color(theme::text_muted())
                            .child(activity.time.clone()),
                    )
                    .into_any_element()
            })
            .collect();

        let activity_body: AnyElement = if activity_rows.is_empty() {
            div()
                .flex()
                .flex_col()
                .gap(px(5.))
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_secondary())
                        .child("本次会话还没有操作记录"),
                )
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(11.))
                .children(activity_rows)
                .into_any_element()
        };

        let activity_panel = card()
            .w_full()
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
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(icon("clock", 15., theme::text_muted()))
                            .child(
                                div()
                                    .text_size(px(14.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme::text())
                                    .child("最近操作"),
                            ),
                    )
                    .when(!activities.is_empty(), |el| {
                        el.child(
                            div()
                                .font_family(theme::FONT_MONO)
                                .text_size(px(10.5))
                                .text_color(theme::text_muted())
                                .child(format!("{} 条", activities.len())),
                        )
                    }),
            )
            .child(activity_body);

        let right_rail = div()
            .flex()
            .flex_none()
            .w(px(342.))
            .flex_col()
            .gap(px(14.))
            .child(updates_panel)
            .child(activity_panel);

        div()
            .id("overview-scroll")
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
                    .child(hero_row)
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(18.))
                            .w_full()
                            .mt(px(22.))
                            .child(active_section)
                            .child(right_rail),
                    ),
            )
            .into_any_element()
    }
}

fn hero_stat(value: String, label: &'static str) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .font_family(theme::FONT_DISPLAY)
                .font_weight(FontWeight::BOLD)
                .text_size(px(20.))
                .line_height(px(25.))
                .text_color(rgb(0xF7FAF5))
                .child(value),
        )
        .child(
            div()
                .text_size(px(10.5))
                .text_color(rgb(0x9DB3A9))
                .child(label),
        )
}

fn active_tool_card(
    name: String,
    version: String,
    source: String,
    has_update: bool,
    cx: &mut Context<AppView>,
) -> Stateful<gpui::Div> {
    let open_name = name.clone();
    card()
        .id(format!("active-tool-{name}"))
        .flex()
        .flex_col()
        .w_full()
        .min_w(px(0.))
        .h(px(98.))
        .p(px(14.))
        .overflow_hidden()
        .justify_between()
        .cursor_pointer()
        .hover(|s| {
            if theme::is_dark() {
                s.border_color(rgb(0x3C5A4B)).bg(rgb(0x1E2C25))
            } else {
                s.border_color(rgb(0xA9CFBB)).bg(rgb(0xFFFEFA))
            }
        })
        .on_click(on_click_view(cx, move |this, cx| {
            this.open_tool(open_name.clone(), cx);
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(11.))
                .child(tool_badge(&name, 40.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .flex_1()
                        .min_w(px(0.))
                        .child(
                            div()
                                .text_size(px(13.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::text())
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(name.clone()),
                        )
                        .child(
                            div()
                                .font_family(theme::FONT_MONO)
                                .text_size(px(11.))
                                .text_color(theme::text_secondary())
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(version),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(px(5.))
                        .child(active_badge())
                        .when(has_update, |el| {
                            el.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(22.))
                                    .rounded(px(6.))
                                    .bg(theme::warn_soft())
                                    .child(icon("circle-arrow-up", 13., theme::warn())),
                            )
                        }),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .child(icon("file-code", 12., theme::text_muted()))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(10.5))
                        .text_color(theme::text_muted())
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(format!("配置来源 · {source}")),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(2.))
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::mint_deep())
                        .child("管理")
                        .child(icon("chevron-right", 11., theme::mint_deep())),
                ),
        )
}
