//! Root entity. Memiliki `AppState`, input pencarian global, dan focus
//! handle untuk key bindings global; feature overlays (search/settings)
//! dirender dari modul `features/*`.

pub mod settings;
pub mod state;

use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, AppContext, Context, Entity, FocusHandle, Window, actions, div,
    ease_in_out, prelude::*, px, rgb,
};

use crate::app::state::{AppState, ModalPhase, View};
use crate::features::search::input::TextInput;

actions!(tally, [ToggleSearch]);

pub struct TallyApp {
    pub state: AppState,
    pub search_input: Entity<TextInput>,
    pub project_input: Entity<TextInput>,
    focus_handle: FocusHandle,
}

impl TallyApp {
    pub fn new(state: AppState, cx: &mut Context<Self>) -> Self {
        let t = state.palette();
        let search_input = cx.new(|cx| {
            TextInput::new(
                cx.focus_handle(),
                t.accent,
                t.text,
                t.font_body,
                t.font_body_lh,
            )
        });
        cx.observe(&search_input, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&search_input, |this, _, event, cx| {
            this.on_search_event(event, cx);
        })
        .detach();

        let project_input = cx.new(|cx| {
            TextInput::new(
                cx.focus_handle(),
                t.accent,
                t.text,
                t.font_body,
                t.font_body_lh,
            )
        });
        cx.observe(&project_input, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&project_input, |this, _, event, cx| {
            this.on_project_input_event(event, cx);
        })
        .detach();

        Self {
            state,
            search_input,
            project_input,
            focus_handle: cx.focus_handle(),
        }
    }
}

impl gpui::Render for TallyApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.state.palette();

        let mut body = div().flex().flex_row().flex_1().min_h_0();
        if self.state.settings.show_sidebar {
            body = body.child(self.render_sidebar(cx));
        }
        let mut main = div().flex_1().min_w_0().flex().flex_col();
        main = match self.state.view {
            View::Board => main.child(self.render_board(cx)),
            View::Editor => main.child(self.render_editor(cx)),
            View::Settings => main.child(self.render_settings_page(cx)),
        };
        // Animasi transisi halaman: fade + slide-down 220ms, kunci animasinya
        // adalah counter pergantian halaman agar selalu bermain ulang.
        let main = if self.state.settings.reduce_motion {
            main.into_any_element()
        } else {
            let transition = self.state.page_transition;
            main.with_animation(
                ("page-transition", transition as usize),
                Animation::new(Duration::from_millis(220)).with_easing(ease_in_out),
                |el, delta| el.opacity(delta).mt(px((1.0 - delta) * 10.0)),
            )
            .into_any_element()
        };
        let body = body.child(main);

        let mut root = div()
            .id("app-root")
            .relative()
            .track_focus(&self.focus_handle)
            .key_context("Tally")
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(t.bg))
            .text_color(rgb(t.text))
            .on_action(cx.listener(|this, _: &ToggleSearch, window, cx| {
                this.toggle_search(window, cx);
            }))
            // Drag move di luar kolom mana pun menghapus highlight drop target
            // (kolom menghentikan propagasi saat kursor berada di atasnya).
            .on_drag_move::<crate::features::board::card::NoteDrag>(
                cx.listener(|this, _, _, _| {
                    this.state.drag_over = None;
                }),
            )
            .child(self.render_header(cx))
            .child(body);

        if self.state.search_phase != ModalPhase::Closed {
            root = root.child(self.render_search_overlay(cx));
        }
        if self.state.project_phase != ModalPhase::Closed {
            root = root.child(self.render_project_modal(cx));
        }
        root
    }
}
