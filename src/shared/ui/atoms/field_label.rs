//! Label field: uppercase kecil, warna redup, rata sesuai arah baca.

use gpui::{App, SharedString, Window, div, prelude::*, px, rgb};

use crate::shared::theme::ThemePalette;

#[derive(IntoElement)]
pub struct FieldLabel {
    palette: ThemePalette,
    text: SharedString,
}

impl FieldLabel {
    pub fn new(t: &ThemePalette, text: impl Into<SharedString>) -> Self {
        Self {
            palette: *t,
            text: text.into(),
        }
    }
}

impl RenderOnce for FieldLabel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let t = self.palette;
        div()
            .text_size(px(t.font_micro))
            .line_height(px(t.font_micro_lh))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(rgb(t.text_faint))
            .when(t.rtl, |this| this.text_right())
            .child(self.text)
    }
}
