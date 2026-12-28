//! Pill berwarna untuk status, prioritas, atau tag.

use gpui::{Hsla, div, prelude::*, px};

pub fn pill(text: &str, color: Hsla) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .rounded_full()
        .border_1()
        .border_color(color.opacity(0.45))
        .bg(color.opacity(0.14))
        .px_2()
        .py_0p5()
        .text_size(px(12.0))
        .line_height(px(16.0))
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(color)
        .child(text.to_string())
}
