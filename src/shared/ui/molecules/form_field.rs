//! Satu baris form: label di atas, kontrol di bawah.

use gpui::{AnyElement, App, SharedString, Window, div, prelude::*};

use crate::shared::theme::ThemePalette;
use crate::shared::ui::atoms::FieldLabel;

#[derive(IntoElement)]
pub struct FormField {
    palette: ThemePalette,
    label: SharedString,
    control: AnyElement,
}

impl FormField {
    pub fn new(
        t: &ThemePalette,
        label: impl Into<SharedString>,
        control: impl IntoElement,
    ) -> Self {
        Self {
            palette: *t,
            label: label.into(),
            control: control.into_any_element(),
        }
    }
}

impl RenderOnce for FormField {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(FieldLabel::new(&self.palette, self.label))
            .child(self.control)
    }
}
