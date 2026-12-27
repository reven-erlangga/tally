//! Root entity. Memiliki `AppState`, input pencarian global, dan focus
//! handle untuk key bindings global; feature overlays (search/settings)
//! dirender dari modul `features/*`.

pub mod settings;
pub mod state;

#[cfg(test)]
mod tests;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, AppContext, Bounds, Context, Entity, FocusHandle, Pixels, Point,
    Window, actions, div, ease_in_out, prelude::*, px, rgb,
};

use crate::app::state::{AppState, ModalPhase, View};
use crate::features::board::card::NoteDrag;
use crate::features::search::input::TextInput;

actions!(tally, [ToggleSearch]);

/// Offset margin animasi perubahan arah pada progress `delta`:
/// elemen mulai `travel` px di luar dari sisi masuknya (kanan untuk RTL,
/// kiri untuk LTR) dan berakhir di 0 — meluncur menyebrangi layar.
fn slide_offset(rtl: bool, delta: f32, travel: f32) -> f32 {
    (1.0 - delta) * if rtl { travel } else { -travel }
}

/// Offset masuk sidebar saat arah berubah, sebagai (pakai margin-right?, nilai px).
/// Di flex RTL item pertama menempel ke kanan, jadi `margin-left` tidak
/// menggesernya sendiri — yang bekerja adalah `margin-right` negatif
/// (mendorongnya keluar tepi kanan) yang kemudian meluncur ke kiri
/// masuk slotnya. Di LTR kebalikannya: `margin-left` negatif.
fn sidebar_slide(rtl: bool, delta: f32) -> (bool, f32) {
    let offset = (1.0 - delta) * -260.0;
    (rtl, offset)
}

pub struct TallyApp {
    pub state: AppState,
    pub search_input: Entity<TextInput>,
    pub project_input: Entity<TextInput>,
    /// Entity ghost drag yang aktif — di-notify tiap gerakan kursor agar
    /// lean (ilusi miring) dan animasi bawaannya ikut hidup.
    pub drag_ghost: Rc<RefCell<Option<Entity<NoteDrag>>>>,
    /// Lean horizontal bersama antara handler drag-move dan ghost.
    pub drag_lean: Rc<Cell<f32>>,
    /// Posisi kursor sebelumnya untuk menghitung dx antar event drag.
    pub drag_prev_pos: Rc<Cell<Option<Point<Pixels>>>>,
    /// Bounds kolom terakhir (dicatat dari drag-move) untuk tahu kapan
    /// kursor berada di luar semua kolom tanpa flicker.
    pub drag_col_bounds: Rc<RefCell<[Option<Bounds<Pixels>>; 4]>>,
    focus_handle: FocusHandle,
}

impl TallyApp {
    pub fn new(state: AppState, cx: &mut Context<Self>) -> Self {
        let t = state.palette();
        let strings = state.strings();
        let rtl = state.settings.language.is_rtl();
        let search_input = cx.new(|cx| {
            TextInput::new(
                cx.focus_handle(),
                t.accent,
                t.text,
                t.font_body,
                t.font_body_lh,
                strings.search_input_placeholder.to_string(),
                rtl,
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
                strings.project_name_placeholder.to_string(),
                rtl,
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
            drag_ghost: Rc::new(RefCell::new(None)),
            drag_lean: Rc::new(Cell::new(0.0)),
            drag_prev_pos: Rc::new(Cell::new(None)),
            drag_col_bounds: Rc::new(RefCell::new([None; 4])),
        }
    }

    /// Hitung ulang lean ghost dari pergerakan kursor dan minta ghost
    /// menggambar ulang (GPUI hanya memanggil render ghost saat dirty).
    pub(crate) fn track_drag_lean(&self, position: Point<Pixels>, cx: &mut gpui::App) {
        if let Some(prev) = self.drag_prev_pos.get() {
            let dx = (position.x - prev.x) / px(1.0);
            let next = crate::features::board::card::lean_for_dx(dx, self.drag_lean.get());
            self.drag_lean.set(next);
        }
        self.drag_prev_pos.set(Some(position));
        if let Some(ghost) = self.drag_ghost.borrow().as_ref() {
            ghost.update(cx, |_, cx| cx.notify());
        }
    }

    /// Drag-move di root: kursor dianggap keluar kolom hanya bila tidak
    /// berada di bounds kolom mana pun (bounds dicatat listener kolom).
    pub(crate) fn handle_root_drag_move(
        &mut self,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.track_drag_lean(position, cx);
        let inside_any = self
            .drag_col_bounds
            .borrow()
            .iter()
            .flatten()
            .any(|bounds| bounds.contains(&position));
        if !inside_any && self.state.set_drag_over(None) {
            cx.notify();
        }
    }

    /// Drag-move di satu kolom: catat bounds-nya, dan jadikan drop target
    /// hanya bila kursor benar-benar berada di dalam kolom itu.
    pub(crate) fn handle_column_drag_move(
        &mut self,
        ix: usize,
        status: crate::features::vault::note::Status,
        bounds: Bounds<Pixels>,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.drag_col_bounds.borrow_mut()[ix] = Some(bounds);
        if bounds.contains(&position) && self.state.set_drag_over(Some(status)) {
            cx.notify();
        }
    }

    /// Bersihkan seluruh state drag (setelah drop atau batal).
    pub(crate) fn finish_drag(&mut self, cx: &mut Context<Self>) {
        let changed = self.state.end_drag();
        *self.drag_ghost.borrow_mut() = None;
        self.drag_lean.set(0.0);
        self.drag_prev_pos.set(None);
        self.drag_col_bounds.borrow_mut().fill(None);
        if changed {
            cx.notify();
        }
    }
}

impl gpui::Render for TallyApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Drag bisa berakhir tanpa event mouse-up di root (mis. dibatalkan);
        // bersihkan state supaya highlight kolom & ghost tidak tertinggal.
        if self.state.dragging_note.is_some() && !cx.has_active_drag() {
            self.state.end_drag();
            *self.drag_ghost.borrow_mut() = None;
            self.drag_lean.set(0.0);
            self.drag_prev_pos.set(None);
            self.drag_col_bounds.borrow_mut().fill(None);
        }
        let t = self.state.palette();

        let mut body = div()
            .flex()
            .flex_row()
            .when(t.rtl, |this| this.flex_row_reverse())
            .flex_1()
            .min_h_0();
        if self.state.settings.show_sidebar {
            let sidebar = div()
                .flex_shrink_0()
                .h_full()
                .child(self.render_sidebar(cx));
            // Animasi perpindahan sisi (LTR↔RTL): sidebar meluncur masuk
            // dari tepi luar layarnya — dari kanan saat menjadi RTL
            // (bergerak ke kiri ke slot kanan), dari kiri saat kembali LTR.
            let sidebar = if self.state.settings.reduce_motion {
                sidebar.into_any_element()
            } else {
                let dir_transition = self.state.direction_transition;
                let rtl = t.rtl;
                sidebar
                    .with_animation(
                        ("sidebar-dir", dir_transition as usize),
                        Animation::new(Duration::from_millis(250)).with_easing(ease_in_out),
                        move |el, delta| {
                            let (use_margin_right, offset) = sidebar_slide(rtl, delta);
                            el.opacity(delta)
                                .when(use_margin_right, |this| this.mr(px(offset)))
                                .when(!use_margin_right, |this| this.ml(px(offset)))
                        },
                    )
                    .into_any_element()
            };
            body = body.child(sidebar);
        }
        let mut main = div().flex_1().min_w_0().flex().flex_col();
        main = match self.state.view {
            View::Dashboard => main.child(self.render_dashboard(cx)),
            View::Kanban => main.child(self.render_kanban(cx)),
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

        // Animasi perubahan arah teks (LTR↔RTL): konten bergeser masuk dari
        // sisi asal bahasa sebelumnya. Kunci animasinya counter arah.
        let body = if self.state.settings.reduce_motion {
            body.into_any_element()
        } else {
            let direction_transition = self.state.direction_transition;
            let rtl = t.rtl;
            body.with_animation(
                ("dir-transition", direction_transition as usize),
                Animation::new(Duration::from_millis(250)).with_easing(ease_in_out),
                move |el, delta| el.opacity(delta).ml(px(slide_offset(rtl, delta, -16.0))),
            )
            .into_any_element()
        };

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
            // Drag move: perbarui lean ghost dan, bila kursor di luar semua
            // kolom, matikan highlight drop target. Handler kolom berjalan
            // setelah ini dan menyalakan highlight untuk kolom yang diinjak.
            .on_drag_move::<NoteDrag>(
                cx.listener(|this, event: &gpui::DragMoveEvent<NoteDrag>, _, cx| {
                    this.handle_root_drag_move(event.event.position, cx);
                }),
            )
            // Mouse-up di luar kolom = drag dibatalkan; bersihkan state drag.
            .on_mouse_up(gpui::MouseButton::Left, cx.listener(|this, _, _, cx| {
                if this.state.dragging_note.is_some() {
                    this.finish_drag(cx);
                }
            }))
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
