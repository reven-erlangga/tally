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
use features::vault::{data, storage};

// Ikon: `gpui-icons` menyajikan katalog Lucide lengkap kami
// (`icons/lucide/...`), komponen GPUI Kit memakai bundle aset kit
// untuk sisanya — satu AssetSource terdaftar yang mendelegasikan.
struct CombinedAssets;

impl gpui::AssetSource for CombinedAssets {
    fn load(
        &self,
        path: &str,
    ) -> gpui::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        if path.starts_with(gpui_icons::LUCIDE_ASSET_NAMESPACE) {
            gpui_icons::LucideAssetSource::new().load(path)
        } else {
            gpui_kit::assets::Assets::new("").load(path)
        }
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        let mut paths = gpui_icons::LucideAssetSource::new().list(path)?;
        paths.extend(gpui_kit::assets::Assets::new("").list(path)?);
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}

fn main() {
    application()
        .with_assets(CombinedAssets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            gpui_kit::init(cx);
            cx.bind_keys([
                KeyBinding::new("ctrl-k", ToggleSearch, None),
                KeyBinding::new("cmd-k", ToggleSearch, None),
            ]);
            let settings = app::settings::load();
            // Buka vault dari disk. Seed hanya saat pertama kali jalan
            // (folder vault belum ada) — file seed langsung tertulis sebagai
            // `.md` nyata. Vault yang sengaja dikosongkan user tetap kosong.
            let vault_root = settings.vault_root();
            let first_run = !vault_root.exists();
            let (mut notes, projects) = match storage::load(&vault_root) {
                Ok(pair) => pair,
                Err(error) => {
                    eprintln!(
                        "tally: vault {} tidak terbaca ({error}); pakai data contoh",
                        vault_root.display()
                    );
                    (data::seed_notes(), Vec::new())
                }
            };
            if first_run {
                notes = data::seed_notes();
                for note in &mut notes {
                    if let Err(error) = storage::save_note(&vault_root, note) {
                        eprintln!("tally: gagal menulis seed {}: {error}", note.title);
                    }
                }
            }
            let system_dark = shared::theme::appearance_is_dark(cx.window_appearance());
            let initial_palette = shared::theme::ThemePalette::resolve(
                settings.theme,
                settings.accent,
                settings.font_size.scale(),
                system_dark,
            );
            shared::theme::apply_kit_theme(cx, &initial_palette);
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
                        let mut state =
                            AppState::new(notes.clone(), settings.clone(), system_dark);
                        // Registry project dari disk menimpa turunan dari note
                        // (warna/ikon pilihan user dipertahankan).
                        if !projects.is_empty() {
                            for project in &projects {
                                if let Some(existing) = state
                                    .projects_list
                                    .iter_mut()
                                    .find(|p| p.name == project.name)
                                {
                                    *existing = project.clone();
                                } else {
                                    state.projects_list.push(project.clone());
                                }
                            }
                            state
                                .projects_list
                                .sort_by(|a, b| a.name.cmp(&b.name));
                        }
                        state.set_vault(vault_root.clone());
                        TallyApp::new(state, cx)
                    });
                    // Ikuti perubahan tema OS secara live (untuk ThemeKind::System).
                    let weak = view.downgrade();
                    window
                        .observe_window_appearance(move |_, app| {
                            let dark =
                                shared::theme::appearance_is_dark(app.window_appearance());
                            weak.update(app, |this, cx| {
                                this.state.system_dark = dark;
                                let palette = this.state.palette();
                                shared::theme::apply_kit_theme(cx, &palette);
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
