//! Titik warna kecil untuk project, status, atau prioritas.

use gpui::{Hsla, div, prelude::*, px};

pub fn dot(color: Hsla) -> impl IntoElement {
    div().w(px(8.0)).h(px(8.0)).rounded_full().bg(color).flex_shrink_0()
}
