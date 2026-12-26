//! Kartu note di board + payload drag-nya.
//!
//! Drag-and-drop memakai API bawaan GPUI 0.3 (`on_drag`/`on_drop`, lihat
//! contoh `drag_drop.rs` di crate gpui): kartu adalah sumber drag, tiap
//! kolom adalah drop target yang mengubah `status` kartu.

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
    position: Point<Pixels>,
}

impl NoteDrag {
    fn at(mut self, position: Point<Pixels>) -> Self {
        self.position = position;
        self
    }
}

/// Ghost yang mengikuti kursor selama drag.
impl gpui::Render for NoteDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<'_, Self>) -> impl IntoElement {
        let ghost = div()
            .w(px(260.0))
            .p_3()
            .rounded_lg()
            .bg(rgb(self.bg))
            .border_1()
            .border_color(rgb(self.border))
            .shadow_md()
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

        // Animasi masuk ghost: fade + naik sedikit, 180ms (dilewati bila reduce motion).
        let ghost = if self.reduce_motion {
            ghost.into_any_element()
        } else {
            ghost
                .with_animation(
                    ("drag-ghost", self.note_id as usize),
                    Animation::new(Duration::from_millis(180)).with_easing(ease_in_out),
                    |el, delta| el.opacity(0.35 + 0.65 * delta).mt(px((1.0 - delta) * -8.0)),
                )
                .into_any_element()
        };

        div()
            .pl(self.position.x - px(130.0))
            .pt(self.position.y - px(18.0))
            .child(ghost)
    }
}

impl TallyApp {
    pub fn render_card(&self, note: &Note, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.state.palette();
        let id = note.id;
        let (done, total) = note.task_progress();
        let excerpt = note.excerpt();

        let mut card = div()
            .id(("note-card", id as usize))
            .w_full()
            .p_3()
            .rounded_lg()
            .bg(rgb(t.card_bg))
            .border_1()
            // Kartu terpilih (mis. baru dibuat lewat + New) berborder accent
            // supaya jelas terlihat di board tanpa berpindah halaman.
            .border_color(if self.state.selected_note == Some(id) {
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
                    position: Point::default(),
                },
                |drag, position, _, cx| cx.new(|_| drag.clone().at(position)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(dot(t.priority_color(note.priority)))
                    .child(
                        div()
                            .text_size(px(t.font_micro)).line_height(px(t.font_micro_lh))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(t.priority_color(note.priority))
                            .child(note.priority.label()),
                    )
                    .child(div().flex_1())
                    .when_some(note.due.clone(), |row, due| {
                        row.child(
                            div()
                                .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                                .text_color(rgb(t.text_faint))
                                .child(format!("Due {due}")),
                        )
                    }),
            )
            .child(
                div()
                    .text_size(px(t.font_body_sm)).line_height(px(t.font_body_sm_lh))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(t.text))
                    .child(note.title.clone()),
            );

        if !excerpt.is_empty() {
            card = card.child(
                div()
                    .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                    .text_color(rgb(t.text_muted))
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
                            .child(format!("{done}/{total} tasks")),
                    ),
            );
        }

        let card = card.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .children(
                    note.tags
                        .iter()
                        .map(|tag| {
                            div()
                                .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
                                .text_color(rgb(t.text_muted))
                                .child(format!("#{tag}"))
                                .into_any()
                        })
                        .collect::<Vec<_>>(),
                )
                .child(div().flex_1())
                .child(
                    div()
                        .text_size(px(t.font_caption)).line_height(px(t.font_caption_lh))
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
