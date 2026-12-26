//! Entry point Tally — hanya bootstrap window GPUI.
//! Urusan aplikasi di `app`, fitur di `features/`, bersama di `shared/`.

mod app;
mod features;
mod shared;

use gpui::{
    App, AppContext, Bounds, KeyBinding, QuitMode, TaskExt, WindowBounds, WindowOptions, px, size,
};
use gpui_platform::application;

use app::ToggleSearch;
use app::TallyApp;
use app::state::AppState;

// Ikon berasal dari crate `gpui-icons` (set Lucide lengkap, ter-embed) —
// didaftarkan sebagai AssetSource di bawah, tanpa folder aset manual.

fn main() {
    application()
        .with_assets(gpui_icons::LucideAssetSource::new())
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            cx.bind_keys([
                KeyBinding::new("ctrl-k", ToggleSearch, None),
                KeyBinding::new("cmd-k", ToggleSearch, None),
            ]);
            let settings = app::settings::load();
            let system_dark = shared::theme::appearance_is_dark(cx.window_appearance());
            let bounds = Bounds::centered(None, size(px(1320.0), px(830.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(gpui::TitlebarOptions {
                        title: Some("Tally".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                move |window, cx| {
                    let view = cx.new(|cx| {
                        TallyApp::new(
                            AppState::new(
                                features::vault::data::seed_notes(),
                                settings,
                                system_dark,
                            ),
                            cx,
                        )
                    });
                    // Ikuti perubahan tema OS secara live (untuk ThemeKind::System).
                    let weak = view.downgrade();
                    window
                        .observe_window_appearance(move |_, app| {
                            let dark =
                                shared::theme::appearance_is_dark(app.window_appearance());
                            weak.update(app, |this, cx| {
                                this.state.system_dark = dark;
                                cx.notify();
                            })
                            .ok();
                        })
                        .detach();
                    view
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
