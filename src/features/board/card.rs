//! Kartu note di board + payload drag-nya.
//!
//! Drag-and-drop memakai API bawaan GPUI 0.3 (`on_drag`/`on_drop`, lihat
//! contoh `drag_drop.rs` di crate gpui): kartu adalah sumber drag, tiap
//! kolom adalah drop target yang mengubah `status` kartu.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, Context, Point, Pixels, Window, div, ease_in_out, prelude::*,
    px, rgb,
};

use crate::app::TallyApp;
use crate::features::vault::note::Note;
use crate::shared::ui::dot;

#[derive(Clone)]
pub struct NoteDrag {
    pub note_id: u64,
    pub title: String,
    pub project: String,
    /// Token palet saat drag dibuat (ghost adalah entity sendiri).
    pub bg: u32,
    pub border: u32,
    pub text: u32,
    pub muted: u32,
    pub font_body_sm: f32,
    pub font_body_sm_lh: f32,
    pub font_caption: f32,
    pub font_caption_lh: f32,
    pub reduce_motion: bool,
    /// Lag horizontal terhaluskan (px) mengikuti kecepatan kursor —
    /// ilusi kemiringan saat kartu diseret cepat ke kiri/kanan.
    pub lean: f32,
    /// Sumber lean bersama dari TallyApp (di-update tiap drag-move).
    /// Bila `Some`, nilainya mengalahkan field `lean` statis.
    pub shared_lean: Option<Rc<Cell<f32>>>,
    pub position: Point<Pixels>,
}

/// Lag horizontal ghost dari kecepatan kursor: target sebanding dx
/// (dibatasi ±18px), dihaluskan mendekati target (faktor 0.35 per event).
/// Murni agar bisa di-unit-test tanpa simulasi drag.
pub(crate) fn lean_for_dx(dx_px: f32, current: f32) -> f32 {
    let target = (dx_px * 0.45).clamp(-18.0, 18.0);
    current + (target - current) * 0.35
}

/// Offset vertikal animasi melayang ghost sepanjang siklus `delta` 0..1.
pub(crate) fn ghost_bob_offset(delta: f32) -> f32 {
    (delta * std::f32::consts::TAU).sin() * 1.6
}

impl NoteDrag {
    fn at(mut self, position: Point<Pixels>) -> Self {
        self.position = position;
        self
    }

    fn lean(mut self, lean: f32) -> Self {
        self.lean = lean;
        self
    }

    fn shared_lean(mut self, lean: Rc<Cell<f32>>) -> Self {
        self.shared_lean = Some(lean);
        self
    }
}

/// Ghost yang mengikuti kursor selama drag.
impl gpui::Render for NoteDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<'_, Self>) -> impl IntoElement {
        let lean = self
            .shared_lean
            .as_ref()
            .map(|lean| lean.get())
            .unwrap_or(self.lean);
        let ghost = div()
            .w(px(260.0))
            .p_3()
            .rounded_lg()
            .bg(rgb(self.bg))
            .border_1()
            .border_color(rgb(self.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_size(px(self.font_body_sm))
                    .line_height(px(self.font_body_sm_lh))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(self.text))
                    .child(self.title.clone()),
            )
            .child(
                div()
                    .text_size(px(self.font_caption))
                    .line_height(px(self.font_caption_lh))
                    .text_color(rgb(self.muted))
                    .child(self.project.clone()),
            );

        // Animasi saat kartu diangkat: (1) fade + naik 180ms, lalu
        // (2) melayang naik-turun halus terus-menerus selama drag.
        let ghost = if self.reduce_motion {
            ghost.into_any_element()
        } else {
            let enter = Animation::new(Duration::from_millis(180)).with_easing(ease_in_out);
            let float = Animation::new(Duration::from_millis(1100)).repeat();
            ghost
                .with_animations(
                    ("drag-ghost", self.note_id as usize),
                    vec![enter, float],
                    |el, phase, delta| {
                        if phase == 0 {
                            el.opacity(0.35 + 0.65 * delta)
                                .mt(px((1.0 - delta) * -10.0))
                        } else {
                            el.opacity(0.97).mt(px(ghost_bob_offset(delta)))
                        }
                    },
                )
                .into_any_element()
        };

        div()
            .pl(self.position.x - px(130.0) - px(lean))
            .pt(self.position.y - px(18.0))
            .child(ghost)
    }
}

impl TallyApp {
    pub fn render_card(&self, note: &Note, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.state.palette();
        let s = self.state.strings();
        let id = note.id;
        let (done, total) = note.task_progress();
        let excerpt = note.excerpt();
        // Kartu asal tetap dirender (tidak disembunyikan) saat diangkat;
        // hanya diberi aksen agar jelas dari kolom mana kartu berasal.
        let dragging = self.state.dragging_note == Some(id);
        let ghost_slot = self.drag_ghost.clone();
        let lean_cell = self.drag_lean.clone();
        let prev_pos = self.drag_prev_pos.clone();
        let app_entity = cx.entity();

        let mut card = div()
            .id(("note-card", id as usize))
            .debug_selector(move || format!("note-card-{id}"))
            .w_full()
            .p_3()
            .rounded_lg()
            .bg(rgb(if dragging { t.card_hover } else { t.card_bg }))
            .border_1()
            // Kartu terpilih (mis. baru dibuat lewat + New) atau yang sedang
            // diangkat berborder accent supaya jelas terlihat di board.
            .border_color(if dragging || self.state.selected_note == Some(id) {
                rgb(t.accent)
            } else {
                rgb(t.border)
            })
            .flex()
            .flex_col()
            .gap_2()
            .cursor_pointer()
            .hover(|style| style.bg(rgb(t.card_hover)))
            .on_click(
                cx.listener(move |this, _, _, _| this.state.open_note(id)),
            )
            .on_drag(
                NoteDrag {
                    note_id: id,
                    title: note.title.clone(),
                    project: note.project.clone(),
                    bg: t.card_hover,
                    border: t.accent,
                    text: t.text,
                    muted: t.text_muted,
                    font_body_sm: t.font_body_sm,
                    font_body_sm_lh: t.font_body_sm_lh,
                    font_caption: t.font_caption,
                    font_caption_lh: t.font_caption_lh,
                    reduce_motion: self.state.settings.reduce_motion,
                    lean: 0.0,
                    shared_lean: None,
                    position: Point::default(),
                },
                move |drag, position, _, cx| {
                    lean_cell.set(0.0);
                    prev_pos.set(None);
                    let shared = lean_cell.clone();
                    let ghost = cx.new(|_| {
                        drag.clone()
                            .at(position)
                            .lean(0.0)
                            .shared_lean(shared.clone())
                    });
                    *ghost_slot.borrow_mut() = Some(ghost.clone());
                    app_entity.update(cx, |this, cx| {
                        this.state.begin_drag(id);
                        cx.notify();
                    });
                    ghost
                },
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .when(t.rtl, |this| this.flex_row_reverse())
                    .child(dot(t.priority_color(note.priority)))
                    .child(
                        div()
                            .text_size(px(t.font_micro)).line_height(px(t.font_micro_lh))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(t.priority_color(note.priority))
                            .child(s.priority_label(note.priority)),
                    )
                    .child(div().flex_1())
                    .when_some(note.due.clone(), |row, due| {
                        row.child(
                            div()
                                .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                                .text_color(rgb(t.text_faint))
                                .child(s.due_label.replace("{date}", &due)),
                        )
                    }),
            )
            .child(
                div()
                    .text_size(px(t.font_body_sm)).line_height(px(t.font_body_sm_lh))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(t.text))
                    .when(t.rtl, |this| this.text_right())
                    .child(note.title.clone()),
            );

        if !excerpt.is_empty() {
            card = card.child(
                div()
                    .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                    .text_color(rgb(t.text_muted))
                    .when(t.rtl, |this| this.text_right())
                    .child(excerpt),
            );
        }

        if total > 0 {
            let frac = done as f32 / total as f32;
            card = card.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .w(px(56.0))
                            .h(px(4.0))
                            .rounded_full()
                            .bg(rgb(t.border))
                            .child(
                                div()
                                    .h_full()
                                    .w(px(56.0 * frac))
                                    .rounded_full()
                                    .bg(rgb(t.accent)),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                            .text_color(rgb(t.text_faint))
                            .child(
                                s.tasks_label
                                    .replace("{done}", &done.to_string())
                                    .replace("{total}", &total.to_string()),
                            ),
                    ),
            );
        }

        let mut bottom = div()
            .flex()
            .items_center()
            .gap_2()
            .when(t.rtl, |this| this.flex_row_reverse());
        for tag in &note.tags {
            bottom = bottom.child(
                div()
                    .text_size(px(t.font_caption))
                    .line_height(px(t.font_caption_lh))
                    .text_color(rgb(t.text_muted))
                    .child(format!("#{tag}")),
            );
        }
        let card = card.child(
            bottom
                .child(div().flex_1())
                .child(
                    div()
                        .text_size(px(t.font_caption))
                        .line_height(px(t.font_caption_lh))
                        .text_color(rgb(t.text_faint))
                        .child(note.updated.clone()),
                ),
        );

        // Animasi masuk kartu: fade + slide-down singkat. Bermain lagi
        // setiap kartu berpindah kolom karena path elemennya berubah.
        if self.state.settings.reduce_motion {
            card.into_any_element()
        } else {
            card.with_animation(
                ("card-in", id as usize),
                Animation::new(Duration::from_millis(200)).with_easing(ease_in_out),
                |el, delta| el.opacity(delta).mt(px((1.0 - delta) * 6.0)),
            )
            .into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ghost_bob_offset, lean_for_dx};

    #[test]
    fn ghost_bob_oscillates_continuously_while_dragged() {
        assert!(ghost_bob_offset(0.0).abs() < 0.001);
        assert!(ghost_bob_offset(0.25) > 1.5);
        assert!(ghost_bob_offset(0.5).abs() < 0.001);
        assert!(ghost_bob_offset(0.75) < -1.5);
        assert!(ghost_bob_offset(1.0).abs() < 0.001);
    }

    #[test]
    fn zero_dx_decays_lean_toward_zero() {
        assert!((lean_for_dx(0.0, 10.0) - 6.5).abs() < 0.01);
        let mut lean = 18.0;
        for _ in 0..30 {
            lean = lean_for_dx(0.0, lean);
        }
        assert!(lean.abs() < 0.1, "lean harus meluruh ke ~0, dapat {lean}");
    }

    #[test]
    fn fast_rightward_drag_leans_positive_and_clamps() {
        assert!((lean_for_dx(1000.0, 0.0) - 6.3).abs() < 0.01);
        let mut lean = 0.0;
        for _ in 0..50 {
            lean = lean_for_dx(1000.0, lean);
            assert!(lean <= 18.0, "lean tidak boleh melewati clamp: {lean}");
        }
        assert!((lean - 18.0).abs() < 0.01);
    }

    #[test]
    fn fast_leftward_drag_mirrors_the_lean() {
        assert!((lean_for_dx(-1000.0, 0.0) + 6.3).abs() < 0.01);
        let mut lean = 0.0;
        for _ in 0..50 {
            lean = lean_for_dx(-1000.0, lean);
        }
        assert!((lean + 18.0).abs() < 0.01);
    }

    #[test]
    fn small_dx_stays_below_the_clamp() {
        // dx 10px/event -> target 4.5px, langkah pertama 1.575px.
        assert!((lean_for_dx(10.0, 0.0) - 1.575).abs() < 0.01);
    }

    #[test]
    fn reversing_direction_crosses_zero_smoothly() {
        let mut lean = 18.0;
        let mut previous = lean;
        for _ in 0..30 {
            lean = lean_for_dx(-1000.0, lean);
            assert!(lean < previous, "harus monoton menurun: {lean} !< {previous}");
            previous = lean;
        }
        assert!(lean < 0.0 && lean > -18.0, "harus menyeberang nol: {lean}");
    }
}
