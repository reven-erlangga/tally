//! Sistem UI bersama, disusun dengan pendekatan atomic design:
//!
//! - [`atoms`] — unit terkecil yang tidak bisa dibagi lagi: tombol, field
//!   teks, dan label field.
//! - [`molecules`] — gabungan beberapa atom: label + kontrol ([`FormField`]).
//!
//! Fitur tidak boleh menyalin gaya tombol/input sendiri; pakai atom di sini
//! supaya jarak, warna, fokus, dan kursor tetap konsisten di seluruh app.
//!
//! [`dot`] dan [`pill`] tetap di sini karena keduanya primitif visual kecil
//! yang dipakai lintas fitur.

pub mod atoms;
pub mod molecules;

pub use atoms::{Button, FieldLabel, TextField};
pub use molecules::FormField;

use gpui::{Hsla, div, prelude::*, px};

/// Titik warna kecil (project, status, prioritas).
pub fn dot(color: Hsla) -> impl IntoElement {
    div().w(px(8.0)).h(px(8.0)).rounded_full().bg(color).flex_shrink_0()
}

/// Pill berwarna untuk status/prioritas/tag.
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
