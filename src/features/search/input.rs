//! Text input satu baris untuk palette pencarian global.
//! Entity terpisah karena butuh state sendiri (fokus, teks, kursor);
//! komunikasi ke parent lewat typed events (`TextInputEvent`):
//! Submit (Enter), Cancel (Esc), Navigate (↑/↓).
//!
//! Keterbatasan v1: tidak ada IME composition — cukup untuk teks ASCII
//! yang diketik langsung (query pencarian, nama project).

use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, Context, EventEmitter, FocusHandle, KeyDownEvent, Window, div,
    ease_in_out, prelude::*, px, rgb,
};

#[derive(Clone, Debug)]
pub enum TextInputEvent {
    Submit,
    Cancel,
    Navigate(i32),
}

pub struct TextInput {
    pub focus_handle: FocusHandle,
    content: String,
    /// Indeks karakter (bukan byte) posisi kursor.
    cursor: usize,
    pub accent: u32,
    pub text_color: u32,
    pub font_size: f32,
    pub font_lh: f32,
    pub placeholder: String,
    pub rtl: bool,
}

impl TextInput {
    pub fn new(
        focus_handle: FocusHandle,
        accent: u32,
        text_color: u32,
        font_size: f32,
        font_lh: f32,
        placeholder: String,
        rtl: bool,
    ) -> Self {
        Self {
            focus_handle,
            content: String::new(),
            cursor: 0,
            accent,
            text_color,
            font_size,
            font_lh,
            placeholder,
            rtl,
        }
    }

    pub fn content(&self) -> &str {
        &self.content
    }

    pub fn clear(&mut self) {
        self.content.clear();
        self.cursor = 0;
    }

    /// Ganti seluruh isi (dipakai test integrasi; runtime memakai ketikan kunci).
    #[cfg(test)]
    pub fn set_content(&mut self, text: &str) {
        self.content = text.to_string();
        self.cursor = self.char_len();
    }

    fn char_len(&self) -> usize {
        self.content.chars().count()
    }

    fn byte_index(&self, char_idx: usize) -> usize {
        self.content
            .char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(self.content.len())
    }

    fn insert_char(&mut self, ch: char) {
        let byte = self.byte_index(self.cursor);
        self.content.insert(byte, ch);
        self.cursor += 1;
    }

    fn remove_char_at(&mut self, char_idx: usize) {
        let start = self.byte_index(char_idx);
        let end = self.byte_index(char_idx + 1);
        self.content.drain(start..end);
    }
}

impl EventEmitter<TextInputEvent> for TextInput {}

impl gpui::Render for TextInput {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let cursor = self.cursor.min(self.char_len());
        let before: String = self.content.chars().take(cursor).collect();
        let after: String = self.content.chars().skip(cursor).collect();
        let caret_color = self.accent;
        let entity_id = cx.entity_id();
        let focus_handle = self.focus_handle.clone();

        let mut row = div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .when(self.rtl, |this| this.flex_row_reverse())
            .text_size(px(self.font_size))
            .line_height(px(self.font_lh));

        // Caret selalu digambar — termasuk saat isi masih kosong — supaya
        // begitu field difokuskan/diklik, kursor ketik langsung terlihat di
        // samping placeholder (dulu caret hilang total saat field kosong).
        let caret = div()
            .debug_selector(|| "text-input-caret".to_string())
            .w(px(2.0))
            .h(px(self.font_lh))
            .flex_shrink_0()
            .mx_0p5()
            .bg(rgb(caret_color))
            .with_animation(
                ("text-input-caret", entity_id),
                Animation::new(Duration::from_millis(900))
                    .repeat()
                    .with_easing(ease_in_out),
                |el, delta| el.opacity(if delta < 0.5 { 1.0 } else { 0.15 }),
            );

        if self.content.is_empty() {
            row = row.child(caret).child(
                div()
                    .text_color(rgb(0x69738a))
                    .when(self.rtl, |this| this.text_right())
                    .child(self.placeholder.clone()),
            );
        } else {
            row = row
                .child(
                    div()
                        .text_color(rgb(self.text_color))
                        .when(self.rtl, |this| this.text_right())
                        .child(before),
                )
                .child(caret)
                .child(
                    div()
                        .text_color(rgb(self.text_color))
                        .when(self.rtl, |this| this.text_right())
                        .child(after),
                );
        }

        div()
            .id(("text-input", entity_id))
            .track_focus(&self.focus_handle)
            .flex()
            .flex_1()
            .min_w_0()
            .cursor_text()
            // Klik di mana pun pada teks memfokuskan field. Sebelumnya klik
            // tidak memindahkan fokus, jadi tidak ada caret yang muncul.
            .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                window.focus(&focus_handle, cx);
                cx.stop_propagation();
                cx.notify(entity_id);
            })
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                let ks = &event.keystroke;
                match ks.key.as_str() {
                    "backspace" => {
                        if this.cursor > 0 {
                            this.cursor -= 1;
                            this.remove_char_at(this.cursor);
                        }
                    }
                    "delete" => {
                        if this.cursor < this.char_len() {
                            this.remove_char_at(this.cursor);
                        }
                    }
                    "left" => this.cursor = this.cursor.saturating_sub(1),
                    "right" => this.cursor = (this.cursor + 1).min(this.char_len()),
                    "enter" => cx.emit(TextInputEvent::Submit),
                    "escape" => cx.emit(TextInputEvent::Cancel),
                    "up" => cx.emit(TextInputEvent::Navigate(-1)),
                    "down" => cx.emit(TextInputEvent::Navigate(1)),
                    _ => {
                        let m = &ks.modifiers;
                        if !m.control && !m.alt && !m.platform {
                            if let Some(text) = &ks.key_char {
                                for ch in text.chars() {
                                    this.insert_char(ch);
                                }
                            }
                        }
                    }
                }
                cx.notify();
            }))
            .child(row)
    }
}
