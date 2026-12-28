//! Latar modal (backdrop) + animasi buka/tutup.
//!
//! Organism ini hanya mengurus bagian yang sama di semua modal:
//! overlay gelap, posisi panel, animasi fade/slide, dan klik di luar panel
//! untuk menutup. Isi panel tetap disusun fitur pemanggil, karena tiap
//! modal punya komposisi sendiri.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, AnyElement, App, ClickEvent, ElementId, SharedString, Window, div,
    ease_in_out, prelude::*, px, rgb,
};

/// Penempatan panel di dalam backdrop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModalAlign {
    /// Di tengah layar — untuk dialog/form.
    #[default]
    Center,
    /// Di atas layar — untuk palette pencarian.
    Top,
}

type DismissHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Overlay modal reusable.
///
/// `key` dipakai untuk membedakan state animasi antar modal; `generation`
/// naik setiap kali modal dibuka/ditutup sehingga animasi lama tidak
/// menimpa animasi baru.
#[derive(IntoElement)]
pub struct ModalBackdrop {
    key: &'static str,
    closing: bool,
    generation: u64,
    reduce_motion: bool,
    align: ModalAlign,
    top_offset: f32,
    id: ElementId,
    on_dismiss: Option<DismissHandler>,
    content: AnyElement,
}

impl ModalBackdrop {
    pub fn new(
        key: &'static str,
        closing: bool,
        generation: u64,
        reduce_motion: bool,
    ) -> Self {
        Self {
            key,
            closing,
            generation,
            reduce_motion,
            align: ModalAlign::default(),
            top_offset: 72.0,
            id: key.into(),
            on_dismiss: None,
            content: div().into_any_element(),
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Panel menempel di atas dengan jarak `offset` px dari tepi atas.
    pub fn align_top(mut self, offset: f32) -> Self {
        self.align = ModalAlign::Top;
        self.top_offset = offset;
        self
    }

    /// Dipanggil saat area gelap di luar panel diklik.
    pub fn on_dismiss(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_dismiss = Some(Box::new(handler));
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.content = child.into_any_element();
        self
    }
}

impl RenderOnce for ModalBackdrop {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let ModalBackdrop {
            key,
            closing,
            generation,
            reduce_motion,
            align,
            top_offset,
            id,
            on_dismiss,
            content,
            ..
        } = self;

        let overlay = div()
            .id(id)
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0()
            .bg(rgb(0x000000).opacity(0.45))
            .flex()
            .when(align == ModalAlign::Center, |this| {
                this.items_center().justify_center()
            })
            .when(align == ModalAlign::Top, |this| {
                this.justify_center().items_start().pt(px(top_offset))
            })
            .on_click(move |event, window, cx| {
                if let Some(handler) = on_dismiss.as_ref() {
                    handler(event, window, cx);
                }
            })
            .child(content);

        if reduce_motion {
            return overlay.into_any_element();
        }

        let generation = generation as usize;
        if closing {
            let animation_id = SharedString::from(format!("{key}-out"));
            overlay
                .with_animation(
                    (animation_id, generation),
                    Animation::new(Duration::from_millis(150)).with_easing(ease_in_out),
                    |el, delta| el.opacity(1.0 - delta).mt(px(delta * -8.0)),
                )
                .into_any_element()
        } else {
            let animation_id = SharedString::from(format!("{key}-in"));
            overlay
                .with_animation(
                    (animation_id, generation),
                    Animation::new(Duration::from_millis(200)).with_easing(ease_in_out),
                    |el, delta| el.opacity(delta).mt(px((1.0 - delta) * -12.0)),
                )
                .into_any_element()
        }
    }
}
