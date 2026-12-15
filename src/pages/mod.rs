mod config;
mod discover;
mod doctor;
mod overview;
mod tools;

use gpui::{Div, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px};

use crate::theme;

pub fn page_header(
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    right: impl IntoElement,
) -> Div {
    let title = title.into();
    let subtitle = subtitle.into();
    div()
        .flex()
        .items_end()
        .justify_between()
        .gap(px(16.))
        .pb(px(20.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(5.))
                .min_w(px(0.))
                .child(
                    div()
                        .text_size(px(27.))
                        .line_height(px(35.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::text())
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(theme::text_secondary())
                        .child(subtitle),
                ),
        )
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(8.))
                .child(right),
        )
}
