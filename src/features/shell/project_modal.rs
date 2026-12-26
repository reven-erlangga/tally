//! Modal "New project": nama + pilihan warna, dengan animasi buka/tutup
//! yang sama seperti palette pencarian global (fase Open → Closing).

use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, Context, Window, div, ease_in_out, prelude::*, px, rgb,
};

use crate::app::TallyApp;
use crate::app::state::{ModalPhase, View};
use crate::features::search::input::TextInputEvent;

impl TallyApp {
    pub fn open_project_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.project_phase = ModalPhase::Open;
        self.state.project_generation += 1;
        self.state.project_error = None;
        self.project_input.update(cx, |input, _| input.clear());
        let handle = self.project_input.read(cx).focus_handle.clone();
        window.focus(&handle, cx);
        cx.notify();
    }

    pub fn close_project_modal(&mut self, cx: &mut Context<Self>) {
        if self.state.project_phase != ModalPhase::Open {
            return;
        }
        self.state.project_phase = ModalPhase::Closing;
        self.state.project_generation += 1;
        let generation = self.state.project_generation;
        let input = self.project_input.clone();
        let waited = cx.background_spawn(async move {
            std::thread::sleep(Duration::from_millis(150));
        });
        cx.spawn(async move |weak, cx| {
            waited.await;
            input.update(cx, |input, _| input.clear());
            weak.update(cx, |this, _| {
                if this.state.project_generation == generation {
                    this.state.project_phase = ModalPhase::Closed;
                    this.state.project_error = None;
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    pub fn submit_project(&mut self, cx: &mut Context<Self>) {
        let name = self.project_input.read(cx).content().trim().to_string();
        if name.is_empty() {
            self.state.project_error = Some("Enter a project name.".to_string());
            cx.notify();
            return;
        }
        if self
            .state
            .create_project(&name, self.state.project_color_selected)
        {
            self.state.project_error = None;
            self.close_project_modal(cx);
            self.state.set_view(View::Board);
        } else {
            self.state.project_error =
                Some("A project with this name already exists.".to_string());
            cx.notify();
        }
    }

    pub fn on_project_input_event(&mut self, event: &TextInputEvent, cx: &mut Context<Self>) {
        match event {
            TextInputEvent::Submit => self.submit_project(cx),
            TextInputEvent::Cancel => self.close_project_modal(cx),
            TextInputEvent::Navigate(_) => {}
        }
    }

    pub fn render_project_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.state.palette();

        let mut circles = div().flex().items_center().gap_2();
        for (ix, hex) in t.project_palette().into_iter().enumerate() {
            let selected = self.state.project_color_selected == ix;
            circles = circles.child(
                div()
                    .id(("project-color", ix))
                    .w(px(28.0))
                    .h(px(28.0))
                    .flex_shrink_0()
                    .rounded_full()
                    .bg(rgb(hex))
                    .border_2()
                    .border_color(if selected { rgb(t.text) } else { rgb(t.border) })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .text_size(px(t.font_body))
                    .line_height(px(t.font_body_lh))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.project_color_selected = ix;
                        this.state.project_error = None;
                        cx.notify();
                    }))
                    .child(if selected { "✓" } else { "" }),
            );
        }

        let mut panel = div()
            .id("project-panel")
            .w(px(440.0))
            .flex()
            .flex_col()
            .gap_4()
            .p_5()
            .rounded_xl()
            .bg(rgb(t.panel_bg))
            .border_1()
            .border_color(rgb(t.border))
            .shadow_lg()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(t.font_title))
                            .line_height(px(t.font_title_lh))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(t.text))
                            .child("New project"),
                    )
                    .child(
                        div()
                            .text_size(px(t.font_caption))
                            .line_height(px(t.font_caption_lh))
                            .text_color(rgb(t.text_muted))
                            .child("Projects group notes into their own kanban board. Create one, then add cards to it."),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(t.font_micro))
                            .line_height(px(t.font_micro_lh))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(t.text_faint))
                            .child("NAME"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .px_3()
                            .py_2()
                            .rounded_lg()
                            .bg(rgb(t.bg))
                            .border_1()
                            .border_color(rgb(t.border))
                            .child(self.project_input.clone()),
                    ),
            );

        if let Some(error) = &self.state.project_error {
            panel = panel.child(
                div()
                    .text_size(px(t.font_caption))
                    .line_height(px(t.font_caption_lh))
                    .text_color(rgb(0xfb7185))
                    .child(error.clone()),
            );
        }

        panel = panel
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(t.font_micro))
                            .line_height(px(t.font_micro_lh))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(t.text_faint))
                            .child("COLOR"),
                    )
                    .child(circles),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1())
                    .child(
                        div()
                            .id("project-cancel")
                            .px_3()
                            .py_2()
                            .rounded_lg()
                            .border_1()
                            .border_color(rgb(t.border))
                            .cursor_pointer()
                            .hover(|style| style.bg(rgb(t.card_hover)))
                            .text_size(px(t.font_body_sm))
                            .line_height(px(t.font_body_sm_lh))
                            .text_color(rgb(t.text_muted))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.close_project_modal(cx);
                            }))
                            .child("Cancel"),
                    )
                    .child(
                        div()
                            .id("project-create")
                            .px_3()
                            .py_2()
                            .rounded_lg()
                            .bg(rgb(t.accent))
                            .cursor_pointer()
                            .hover(|style| style.opacity(0.88))
                            .text_size(px(t.font_body_sm))
                            .line_height(px(t.font_body_sm_lh))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(t.on_accent))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.submit_project(cx);
                            }))
                            .child("Create project"),
                    ),
            );

        let overlay = div()
            .id("project-backdrop")
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0()
            .bg(rgb(0x000000).opacity(0.45))
            .flex()
            .items_center()
            .justify_center()
            .on_click(cx.listener(|this, _, _, cx| this.close_project_modal(cx)))
            .child(panel);

        let generation = self.state.project_generation as usize;
        match self.state.project_phase {
            ModalPhase::Closing => overlay
                .with_animation(
                    ("project-modal-out", generation),
                    Animation::new(Duration::from_millis(150)).with_easing(ease_in_out),
                    |el, delta| el.opacity(1.0 - delta).mt(px(delta * -8.0)),
                )
                .into_any_element(),
            _ => overlay
                .with_animation(
                    ("project-modal-in", generation),
                    Animation::new(Duration::from_millis(200)).with_easing(ease_in_out),
                    |el, delta| el.opacity(delta).mt(px((1.0 - delta) * -12.0)),
                )
                .into_any_element(),
        }
    }
}
