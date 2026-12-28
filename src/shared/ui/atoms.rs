//! Atom: unit UI terkecil yang tidak bisa dipecah lagi.
//!
//! Semua atom mengambil [`ThemePalette`] dari pemanggil (bukan membaca state
//! global) supaya tetap murni, mudah dites, dan otomatis mengikuti tema,
//! aksen, serta mode RTL yang sedang aktif.
//!
//! Yang ada di sini:
//! - [`Button`] — tombol dengan varian, ukuran, dan ikon opsional. Klik
//!   memakai `cursor_pointer` agar jelas bisa ditekan.
//! - [`TextField`] — cangkang field teks di sekitar entity `TextInput`.
//!   Seluruh area field (termasuk padding) memberi fokus ke input saat
//!   diklik dan memakai kursor teks (I-beam), bukan panah.
//! - [`FieldLabel`] — label kecil uppercase di atas kontrol.

use gpui::{
    App, ClickEvent, ElementId, Entity, Hsla, SharedString, Window, div, prelude::*, px, rgb,
};
use gpui_kit::component::{Icon, IconName, Sizable as _};

use crate::features::search::input::TextInput;
use crate::shared::theme::ThemePalette;

/// Varian visual tombol. Varian menentukan warna latar, teks, dan border;
/// ukuran dan perilaku (hover, fokus) tetap sama.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// Aksi utama: latar aksen, teks kontras.
    #[default]
    Primary,
    /// Aksi sekunder: latar transparan dengan border.
    Outline,
}

/// Ukuran tombol. `Small` dipakai di toolbar dan footer modal, `Medium`
/// untuk aksi utama di halaman.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Tombol reusable seluruh app.
///
/// ```ignore
/// Button::new("save", &t, "Simpan")
///     .primary()
///     .small()
///     .on_click(cx.listener(|this, _, _, cx| this.save(cx)))
/// ```
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    palette: ThemePalette,
    label: SharedString,
    variant: ButtonVariant,
    size: ButtonSize,
    icon: Option<IconName>,
    debug_selector: Option<&'static str>,
    on_click: Option<ClickHandler>,
}

impl Button {
    pub fn new(
        id: impl Into<ElementId>,
        t: &ThemePalette,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            palette: *t,
            label: label.into(),
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            icon: None,
            debug_selector: None,
            on_click: None,
        }
    }

    pub fn primary(mut self) -> Self {
        self.variant = ButtonVariant::Primary;
        self
    }

    pub fn outline(mut self) -> Self {
        self.variant = ButtonVariant::Outline;
        self
    }

    pub fn small(mut self) -> Self {
        self.size = ButtonSize::Small;
        self
    }

    /// Ikon kit di kiri label (mengikuti arah baca RTL).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    /// Penanda stabil untuk tes UI (`cx.debug_bounds`).
    #[cfg(test)]
    pub fn debug_selector(mut self, selector: &'static str) -> Self {
        self.debug_selector = Some(selector);
        self
    }
}

/// Geser lightness warna sedikit ke arah yang kontras dengan latarnya.
fn hover_tint(color: Hsla) -> Hsla {
    let delta = if color.l < 0.5 { 0.08 } else { -0.08 };
    Hsla {
        l: (color.l + delta).clamp(0.0, 1.0),
        ..color
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let t = self.palette;
        let accent: Hsla = rgb(t.accent).into();
        let card_hover: Hsla = rgb(t.card_hover).into();

        let (bg, fg, border, hover_bg): (Hsla, Hsla, Hsla, Hsla) = match self.variant {
            ButtonVariant::Primary => {
                (accent, rgb(t.on_accent).into(), accent, hover_tint(accent))
            }
            ButtonVariant::Outline => (
                gpui::transparent_black(),
                rgb(t.text).into(),
                rgb(t.border).into(),
                card_hover,
            ),
        };

        let (height, pad_x, text_size, text_lh, icon_size) = match self.size {
            ButtonSize::Small => (30.0, 10.0, t.font_body_sm, t.font_body_sm_lh, 14.0),
            ButtonSize::Medium => (38.0, 14.0, t.font_body, t.font_body_lh, 15.0),
        };

        let on_click = self.on_click;

        div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .gap_1p5()
            .flex_shrink_0()
            .h(px(height))
            .px(px(pad_x))
            .rounded_lg()
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_size(px(text_size))
            .line_height(px(text_lh))
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(fg)
            .when(t.rtl, |this| this.flex_row_reverse())
            .when_some(self.debug_selector, |this, selector| {
                this.debug_selector(move || selector.to_string())
            })
            .cursor_pointer()
            .hover(move |style| style.bg(hover_bg))
            .when_some(on_click, |this, handler| this.on_click(handler))
            .when_some(self.icon, |this, icon| {
                this.child(Icon::new(icon).with_size(px(icon_size)).text_color(fg))
            })
            .child(self.label)
    }
}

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

/// Label field: uppercase kecil, warna redup, rata sesuai arah baca.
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

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{Context, Modifiers, MouseButton, Render, TestAppContext, Window, div};

    use super::*;
    use crate::shared::theme::{Accent, ThemeKind, ThemePalette};

    struct Harness {
        palette: ThemePalette,
        clicks: Rc<Cell<usize>>,
    }

    impl Render for Harness {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let t = self.palette;
            let clicks = self.clicks.clone();
            div().size_full().child(
                Button::new("atom-save", &t, "Simpan")
                    .primary()
                    .debug_selector("atom-save")
                    .on_click(move |_, _, _| {
                        let next = clicks.get() + 1;
                        clicks.set(next);
                    }),
            )
        }
    }

    #[gpui::test]
    fn button_atom_runs_its_click_handler(cx: &mut TestAppContext) {
        cx.update(|cx| gpui_kit::init(cx));
        let clicks = Rc::new(Cell::new(0));
        let counter = clicks.clone();
        let palette = ThemePalette::resolve(ThemeKind::Dark, Accent::Emerald, 1.0, true);
        let (_view, cx) = cx.add_window_view(move |_, _| Harness {
            palette,
            clicks: counter,
        });

        let bounds = cx.debug_bounds("atom-save").expect("tombol atom");
        cx.simulate_mouse_down(bounds.center(), MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_up(bounds.center(), MouseButton::Left, Modifiers::default());
        cx.run_until_parked();

        assert_eq!(clicks.get(), 1, "klik harus menjalankan handler tombol");
    }
}
