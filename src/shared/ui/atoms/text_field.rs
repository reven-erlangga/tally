//! Cangkang field teks reusable di sekitar entity `TextInput`.

use gpui::{App, ElementId, Entity, Window, div, prelude::*, rgb};

use crate::features::search::input::TextInput;
use crate::shared::theme::ThemePalette;

/// Gaya cangkang [`TextField`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextFieldStyle {
    /// Kotak dengan latar, border, dan padding — untuk form/modal.
    #[default]
    Boxed,
    /// Tanpa latar/border/padding — untuk input inline di dalam baris.
    Bare,
}

/// Field teks reusable di sekitar entity [`TextInput`].
///
/// Tanggung jawabnya adalah hal-hal yang tidak digambar `TextInput` sendiri:
/// cangkang (latar/border/padding), kursor teks, dan memfokuskan input saat
/// area mana pun di field diklik — termasuk padding, bukan hanya teksnya.
#[derive(IntoElement)]
pub struct TextField {
    id: ElementId,
    palette: ThemePalette,
    input: Entity<TextInput>,
    style: TextFieldStyle,
    debug_selector: Option<&'static str>,
}

impl TextField {
    pub fn new(id: impl Into<ElementId>, t: &ThemePalette, input: Entity<TextInput>) -> Self {
        Self {
            id: id.into(),
            palette: *t,
            input,
            style: TextFieldStyle::default(),
            debug_selector: None,
        }
    }

    /// Input inline tanpa cangkang (mis. di header palette pencarian).
    pub fn bare(mut self) -> Self {
        self.style = TextFieldStyle::Bare;
        self
    }

    pub fn debug_selector(mut self, selector: &'static str) -> Self {
        self.debug_selector = Some(selector);
        self
    }
}

impl RenderOnce for TextField {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = self.palette;
        let input = self.input;
        let focus_handle = input.read(cx).focus_handle.clone();
        let boxed = self.style == TextFieldStyle::Boxed;

        div()
            .id(self.id)
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            // Field teks memakai kursor I-beam (konvensi desktop). Bila produk
            // memang ingin kursor tangan, cukup ganti dengan `cursor_pointer()`.
            .cursor_text()
            .when(boxed, |this| {
                this.px_3()
                    .py_2()
                    .rounded_lg()
                    .bg(rgb(t.bg))
                    .border_1()
                    .border_color(rgb(t.border))
                    .hover(|style| style.border_color(rgb(t.accent)))
            })
            .when_some(self.debug_selector, |this, selector| {
                this.debug_selector(move || selector.to_string())
            })
            .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                window.focus(&focus_handle, cx);
                cx.stop_propagation();
            })
            .child(input)
    }
}
