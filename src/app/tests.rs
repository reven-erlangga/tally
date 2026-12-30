//! Feature test: alur pengguna nyata lewat GPUI TestAppContext —
//! bind key, buka palette pencarian dengan Ctrl+K, ketik query,
//! submit sampai note terbuka; buat project lewat modal; dan alur
//! "+ New note" / tema System di level entity.

use super::*;
use gpui::{KeyBinding, TestAppContext, VisualTestContext};

use crate::app::state::ModalPhase;
use crate::features::search::input::TextInputEvent;
use crate::features::vault::data::seed_notes;
use crate::features::vault::note::Status;
use crate::shared::i18n::Language;
use crate::shared::theme::ThemeKind;

fn setup<'a>(
    cx: &'a mut TestAppContext,
) -> (Entity<TallyApp>, &'a mut VisualTestContext) {
    cx.update(|cx| gpui_kit::init(cx));
    cx.add_window_view(|_, cx| {
        TallyApp::new(
            AppState::new(
                seed_notes(),
                crate::app::settings::Settings::default(),
                true,
            ),
            cx,
        )
    })
}

#[gpui::test]
fn ctrl_k_opens_global_search_and_submit_opens_the_note(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);

    cx.update(|_, cx| {
        cx.bind_keys([KeyBinding::new("ctrl-k", ToggleSearch, None)]);
    });
    // Fokuskan root agar action dispatch menemukan handler ToggleSearch.
    view.update_in(cx, |this, window, cx| {
        let handle = this.focus_handle.clone();
        window.focus(&handle, cx);
    });

    cx.simulate_keystrokes("ctrl-k");
    assert_eq!(
        view.read_with(cx, |this, _| this.state.search_phase),
        ModalPhase::Open
    );

    cx.simulate_keystrokes("t a l l y");
    let input = view.read_with(cx, |this, _| this.search_input.clone());
    assert_eq!(input.read_with(cx, |i, _| i.content().to_string()), "tally");

    cx.simulate_keystrokes("enter");
    let (phase, view_kind, title) = view.read_with(cx, |this, _| {
        (
            this.state.search_phase,
            this.state.view,
            this.state.selected().map(|n| n.title.clone()),
        )
    });
    assert_ne!(phase, ModalPhase::Open, "palette harus mulai menutup");
    assert_eq!(view_kind, View::Editor);
    let title = title.expect("sebuah note harus terpilih");
    assert!(title.starts_with("Bangun UI"), "judul terpilih: {title}");
}

#[gpui::test]
fn project_modal_creates_project_and_lands_on_its_kanban(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);

    view.update_in(cx, |this, window, cx| this.open_project_modal(window, cx));
    assert_eq!(
        view.read_with(cx, |this, _| this.state.project_phase),
        ModalPhase::Open
    );

    let input = view.read_with(cx, |this, _| this.project_input.clone());
    input.update(cx, |input, _| input.set_content("website"));
    view.update(cx, |this, _| this.state.project_color_selected = 2);
    input.update(cx, |_, cx| cx.emit(TextInputEvent::Submit));

    let (filter, kind, color) = view.read_with(cx, |this, _| {
        (
            this.state.project_filter.clone(),
            this.state.view,
            this.state.project_color_index("website"),
        )
    });
    assert_eq!(filter.as_deref(), Some("website"));
    assert_eq!(kind, View::Kanban);
    assert_eq!(color, 2);
    assert!(view.read_with(cx, |this, _| this.state
        .projects_list
        .iter()
        .any(|p| p.name == "website")));
}

#[gpui::test]
fn project_modal_icon_picker_selects_and_saves_the_chosen_icon(cx: &mut TestAppContext) {
    use crate::shared::project_icons;
    use gpui::{Modifiers, MouseButton};

    let (view, cx) = setup(cx);
    view.update_in(cx, |this, window, cx| this.open_project_modal(window, cx));
    cx.run_until_parked();

    // Default: Folder (indeks 0) — sama dengan proyek lama tanpa pilihan.
    assert_eq!(
        view.read_with(cx, |this, _| this.state.project_icon_selected),
        project_icons::DEFAULT_ICON_INDEX
    );

    // Panel ikon tertutup saat modal dibuka: grid hanya muncul setelah
    // tombol ikon di dalam input diklik.
    assert!(
        cx.debug_bounds("project-icon-panel").is_none(),
        "panel ikon harus tertutup saat modal baru dibuka"
    );
    let trigger = cx
        .debug_bounds("project-icon-trigger")
        .expect("tombol ikon di dalam input nama");
    cx.simulate_mouse_down(trigger.center(), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(trigger.center(), MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |this, _| this.state.project_icon_panel),
        ModalPhase::Open,
        "klik tombol ikon membuka panel"
    );
    assert!(
        cx.debug_bounds("project-icon-panel").is_some(),
        "panel ikon harus terlihat setelah diklik"
    );

    // Seluruh katalog (48 ikon) tersusun di grid: 8 kolom × 6 baris.
    let first = cx.debug_bounds("project-icon-0").expect("sel pertama");
    let same_row = cx.debug_bounds("project-icon-7").expect("sel ke-7");
    let next_row = cx.debug_bounds("project-icon-8").expect("sel ke-8");
    let last = cx.debug_bounds("project-icon-47").expect("sel ke-47");
    assert!(
        same_row.origin.y == first.origin.y && same_row.origin.x > first.origin.x,
        "8 ikon pertama harus satu baris"
    );
    assert!(
        next_row.origin.y > first.origin.y && next_row.origin.x == first.origin.x,
        "ikon ke-8 harus turun ke baris berikutnya"
    );
    assert!(
        last.origin.y > next_row.origin.y,
        "48 ikon harus mengisi 6 baris, bukan terpotong"
    );

    // Grid ikon benar-benar bisa diklik.
    let cell = cx.debug_bounds("project-icon-5").expect("sel ikon ke-5");
    cx.simulate_mouse_down(cell.center(), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(cell.center(), MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |this, _| this.state.project_icon_selected),
        5,
        "klik sel harus memilih ikon itu"
    );
    assert_ne!(
        view.read_with(cx, |this, _| this.state.project_icon_panel),
        ModalPhase::Open,
        "memilih ikon menutup panel"
    );
    let input = view.read_with(cx, |this, _| this.project_input.clone());
    input.update(cx, |input, _| input.set_content("icon-test"));
    input.update(cx, |_, cx| cx.emit(TextInputEvent::Submit));

    let (icon, saved, summary) = view.read_with(cx, |this, _| {
        (
            this.state.project_icon("icon-test"),
            this.state.project_icon_index("icon-test"),
            this.state
                .project_summaries()
                .iter()
                .find(|p| p.name == "icon-test")
                .map(|p| p.icon_index),
        )
    });
    assert_eq!(saved, 5, "ikon pilihan tersimpan di proyek");
    assert_eq!(icon, project_icons::icon_at(5));
    assert_eq!(summary, Some(5), "kartu dashboard memakai ikon itu");
    assert!(view.read_with(cx, |this, _| this.state
        .projects_list
        .iter()
        .any(|p| p.name == "icon-test" && p.icon_index == 5)));
}

#[gpui::test]
fn new_note_stays_on_kanban_and_selects_the_card(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);

    // Buka note pertama ke editor, lalu simulasi handler tombol + New note.
    view.update(cx, |this, _| {
        let id = this.state.notes[0].id;
        this.state.open_note(id);
    });
    assert_eq!(view.read_with(cx, |this, _| this.state.view), View::Editor);

    view.update(cx, |this, _| {
        this.state.add_note(Status::Backlog);
        this.state.set_view(View::Kanban);
    });

    let (kind, title, project) = view.read_with(cx, |this, _| {
        let note = this.state.selected().expect("kartu baru terpilih");
        (this.state.view, note.title.clone(), note.project.clone())
    });
    assert_eq!(kind, View::Kanban);
    assert_eq!(title, "Untitled note");
    assert_eq!(project, "inbox");
}

/// Setup dengan vault nyata di folder sementara: seed ditulis ke disk
/// lebih dulu, lalu state dimuat persis seperti `main` (load → attach).
fn setup_with_vault<'a>(
    cx: &'a mut TestAppContext,
) -> (Entity<TallyApp>, &'a mut VisualTestContext, tempfile::TempDir) {
    let dir = tempfile::tempdir().expect("vault sementara");
    let (notes, projects) =
        crate::features::vault::storage::load(dir.path()).expect("load vault kosong");
    cx.update(|cx| gpui_kit::init(cx));
    let (view, cx) = cx.add_window_view(|_, cx| {
        let mut state = AppState::new(
            if notes.is_empty() {
                crate::features::vault::data::seed_notes()
            } else {
                notes.clone()
            },
            crate::app::settings::Settings::default(),
            true,
        );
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
        state.set_vault(dir.path().to_path_buf());
        TallyApp::new(state, cx)
    });
    (view, cx, dir)
}

#[gpui::test]
fn new_note_from_the_header_lands_in_the_vault_as_md(cx: &mut TestAppContext) {
    let (view, cx, dir) = setup_with_vault(cx);

    // Aksi yang sama dengan klik tombol "+ New note" di header.
    view.update(cx, |this, _| {
        this.state.add_note(Status::Backlog);
        this.state.set_view(View::Kanban);
    });

    let md_files: Vec<_> = std::fs::read_dir(dir.path())
        .expect("baca vault")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    assert!(
        !md_files.is_empty(),
        "vault harus berisi file .md setelah New note"
    );
    let raw = std::fs::read_to_string(&md_files[0]).expect("baca file");
    assert!(raw.starts_with("---\n"), "frontmatter di awal file: {raw:?}");
    assert!(raw.contains("status: backlog"), "status: {raw:?}");

    // Muat ulang vault → kartu yang sama terlihat lagi (persistensi nyata).
    let (reloaded, _) = crate::features::vault::storage::load(dir.path()).expect("reload");
    assert!(
        reloaded.iter().any(|n| n.title == "Untitled note"),
        "catatan harus hidup di disk: {:?}",
        reloaded.iter().map(|n| &n.title).collect::<Vec<_>>()
    );
}

#[gpui::test]
fn system_theme_follows_the_os_flag(cx: &mut TestAppContext) {    let (view, cx) = setup(cx);

    view.update(cx, |this, _| {
        this.state.settings.theme = ThemeKind::System;
        this.state.system_dark = true;
    });
    let bg_when_os_dark = view.read_with(cx, |this, _| this.state.palette().bg);

    view.update(cx, |this, _| {
        this.state.settings.theme = ThemeKind::Dark;
    });
    let bg_dark = view.read_with(cx, |this, _| this.state.palette().bg);
    assert_eq!(bg_when_os_dark, bg_dark);

    view.update(cx, |this, _| {
        this.state.settings.theme = ThemeKind::System;
        this.state.system_dark = false;
    });
    let bg_when_os_light = view.read_with(cx, |this, _| this.state.palette().bg);
    assert_ne!(bg_when_os_light, bg_dark);
}

/// Context headless dengan renderer sungguhan agar screenshot bisa diambil.
fn headless_cx() -> gpui::HeadlessAppContext {
    let text_system: std::sync::Arc<dyn gpui::PlatformTextSystem> =
        std::sync::Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("DejaVu Sans"));
    gpui::HeadlessAppContext::with_platform(
        text_system,
        std::sync::Arc::new(crate::CombinedAssets),
        || gpui_platform::current_headless_renderer(),
    )
}

#[test]
fn column_outline_appears_when_drag_targets_it() {
    let mut cx = headless_cx();
    cx.update(|cx| gpui_kit::init(cx));

    let mut settings = crate::app::settings::Settings::default();
    settings.reduce_motion = true;
    let view = cx
        .open_window(gpui::size(gpui::px(1280.0), gpui::px(900.0)), |_, cx| {
            cx.new(|cx| {
                TallyApp::new(AppState::new(seed_notes(), settings, true), cx)
            })
        })
        .expect("window headless harus terbuka");
    let handle: gpui::AnyWindowHandle = view.into();
    cx.run_until_parked();

    let accent_pixels = |img: &image::RgbaImage| -> usize {
        let mut count = 0usize;
        for y in 0..img.height() {
            for x in 0..img.width() {
                let p = img.get_pixel(x, y).0;
                // Emerald aksen (52,211,153) dan campurannya dengan panel.
                if p[1] > 150 && p[0] < 110 && p[2] > 80 && p[2] < 215 {
                    count += 1;
                }
            }
        }
        count
    };

    let before = cx.capture_screenshot(handle).expect("screenshot awal");
    let accent_before = accent_pixels(&before);

    let _ = view.update(&mut cx, |this, _, cx| {
        this.state.set_drag_over(Some(Status::Todo));
        cx.notify();
    });
    cx.run_until_parked();

    let during = cx
        .capture_screenshot(handle)
        .expect("screenshot saat kolom jadi target");
    let accent_during = accent_pixels(&during);
    assert!(
        accent_during > accent_before + 500,
        "outline aksen Todo harus menyala saat jadi drop target: sebelum={accent_before} saat={accent_during}"
    );

    let _ = view.update(&mut cx, |this, _, cx| {
        this.state.set_drag_over(None);
        cx.notify();
    });
    cx.run_until_parked();

    let after = cx.capture_screenshot(handle).expect("screenshot setelah drag pergi");
    let accent_after = accent_pixels(&after);
    assert!(
        accent_after < accent_during,
        "outline Todo harus padam setelah drag pergi: {accent_after} !< {accent_during}"
    );
}

/// Kirim input mouse ke window headless (drag nyata, bukan set state).
fn headless_mouse(cx: &mut gpui::HeadlessAppContext, handle: gpui::AnyWindowHandle, input: gpui::PlatformInput) {
    cx.update_window(handle, |_, window, cx| {
        let _ = window.dispatch_event(input, cx);
    })
    .expect("dispatch input headless");
    cx.run_until_parked();
}

fn save_shot(img: &image::RgbaImage, name: &str) {
    if let Ok(dir) = std::env::var("TALLY_SHOT_DIR") {
        let _ = img.save(std::path::Path::new(&dir).join(name));
    }
}

#[test]
fn real_drag_keeps_source_card_visible_and_lights_target_column() {
    use gpui::{
        Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PlatformInput, point,
        px,
    };

    let mut cx = headless_cx();
    cx.update(|cx| gpui_kit::init(cx));

    let mut settings = crate::app::settings::Settings::default();
    settings.reduce_motion = true;
    let view = cx
        .open_window(gpui::size(gpui::px(1280.0), gpui::px(900.0)), |_, cx| {
            cx.new(|cx| TallyApp::new(AppState::new(seed_notes(), settings, true), cx))
        })
        .expect("window headless harus terbuka");
    let handle: gpui::AnyWindowHandle = view.into();
    cx.run_until_parked();

    // Koordinat logis layout; screenshot headless memakai skala 2x.
    // Wilayah kartu note 3 (kolom Backlog) dan tepi kiri/kanan kolom Todo.
    let logical_card_region = (290.0, 735.0, 558.0, 888.0);
    let logical_outline_strips = [(576.0, 592.0), (856.0, 872.0)];
    let logical_todo_box = (580.0, 500.0, 868.0, 895.0);
    let scale = |img: &image::RgbaImage| img.width() as f32 / 1280.0;

    let count_color = |img: &image::RgbaImage,
                       area: (f32, f32, f32, f32),
                       rgb: [u8; 3],
                       tol: i32| {
        let s = scale(img);
        let mut count = 0usize;
        let x0 = (area.0 * s) as u32;
        let y0 = (area.1 * s) as u32;
        let x1 = ((area.2 * s) as u32).min(img.width());
        let y1 = ((area.3 * s) as u32).min(img.height());
        for y in y0..y1 {
            for x in x0..x1 {
                let p = img.get_pixel(x, y).0;
                if (p[0] as i32 - rgb[0] as i32).abs() <= tol
                    && (p[1] as i32 - rgb[1] as i32).abs() <= tol
                    && (p[2] as i32 - rgb[2] as i32).abs() <= tol
                {
                    count += 1;
                }
            }
        }
        count
    };
    let accent_pixels = |img: &image::RgbaImage| -> usize {
        let s = scale(img);
        let mut count = 0usize;
        let y0 = (500.0 * s) as u32;
        let y1 = ((895.0 * s) as u32).min(img.height());
        for y in y0..y1 {
            for &(lx0, lx1) in &logical_outline_strips {
                let x0 = (lx0 * s) as u32;
                let x1 = ((lx1 * s) as u32).min(img.width());
                for x in x0..x1 {
                    let p = img.get_pixel(x, y).0;
                    if p[1] > 150 && p[0] < 110 && p[2] > 80 && p[2] < 215 {
                        count += 1;
                    }
                }
            }
        }
        count
    };
    let accent_card_border = |img: &image::RgbaImage| -> usize {
        count_color(img, logical_card_region, [0x34, 0xd3, 0x99], 18)
    };

    let before = cx.capture_screenshot(handle).expect("shot awal");
    save_shot(&before, "drag-0-before.png");
    let accent_before = accent_pixels(&before);
    let card_accent_before = accent_card_border(&before);
    let hover_bg_in_todo_before =
        count_color(&before, logical_todo_box, [39, 48, 61], 4);

    let start = point(px(424.0), px(810.0)); // tengah kartu note 3 (di bawah ringkasan dashboard)
    let todo_center = point(px(724.0), px(560.0));

    headless_mouse(
        &mut cx,
        handle,
        PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position: start,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        }),
    );
    for step in [point(px(448.0), px(810.0)), point(px(600.0), px(700.0)), todo_center] {
        headless_mouse(
            &mut cx,
            handle,
            PlatformInput::MouseMove(MouseMoveEvent {
                position: step,
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::default(),
            }),
        );
    }

    let (drag_over, dragging) = cx
        .update(|app| {
            view.read_with(app, |this, _| {
                (this.state.drag_over, this.state.dragging_note)
            })
        })
        .expect("baca state drag");
    assert_eq!(drag_over, Some(Status::Todo), "kursor di kolom Todo");
    assert_eq!(dragging, Some(3));

    let during = cx.capture_screenshot(handle).expect("shot saat drag");
    save_shot(&during, "drag-1-over-todo.png");

    // 1) Kartu asal tetap tampil di kolomnya (tidak di-hide), sekadar diberi
    //    latar hover + border primary sebagai penanda sumber drag.
    let source_bg_during = count_color(&during, logical_card_region, [39, 48, 61], 4);
    assert!(
        source_bg_during > 10_000,
        "kartu asal harus tetap terlihat saat drag: {source_bg_during} piksel latar"
    );
    let accent_card_during = accent_card_border(&during);
    assert!(
        accent_card_during > card_accent_before + 100,
        "kartu asal harus punya border primary saat diangkat: {accent_card_during} vs {card_accent_before}"
    );

    // 2) Ghost kartu tampil mengikuti kursor di kolom Todo.
    let ghost_bg_during = count_color(&during, logical_todo_box, [39, 48, 61], 4);
    assert!(
        ghost_bg_during > hover_bg_in_todo_before + 10_000,
        "ghost kartu harus tampil di sekitar kursor: {ghost_bg_during} vs {hover_bg_in_todo_before}"
    );

    // 3) Tepi kolom Todo ber-border primary (aksen) saat jadi drop target.
    let accent_during = accent_pixels(&during);
    assert!(
        accent_during > accent_before + 150,
        "outline primary kolom Todo harus menyala: sebelum={accent_before} saat={accent_during}"
    );

    // 4) Drop: note pindah ke Todo, highlight & ghost padam.
    headless_mouse(
        &mut cx,
        handle,
        PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position: todo_center,
            modifiers: Modifiers::default(),
            click_count: 1,
        }),
    );
    let (status, drag_over, dragging) = cx
        .update(|app| {
            view.read_with(app, |this, _| {
                (
                    this.state.note(3).expect("note 3").status,
                    this.state.drag_over,
                    this.state.dragging_note,
                )
            })
        })
        .expect("baca state setelah drop");
    assert_eq!(status, Status::Todo);
    assert_eq!(drag_over, None);
    assert_eq!(dragging, None);

    let after = cx.capture_screenshot(handle).expect("shot setelah drop");
    save_shot(&after, "drag-2-after-drop.png");
    let accent_after = accent_pixels(&after);
    assert!(
        accent_after < accent_before + 50,
        "outline harus padam setelah drop: {accent_after} vs sebelum {accent_before}"
    );
}

#[test]
fn ghost_lean_shifts_card_against_cursor_direction() {
    use gpui::{point, px};

    use crate::features::board::card::NoteDrag;

    let mut cx = headless_cx();
    cx.update(|cx| gpui_kit::init(cx));

    let ghost = cx
        .open_window(gpui::size(gpui::px(1280.0), gpui::px(900.0)), |_, cx| {
            cx.new(|_| NoteDrag {
                note_id: 1,
                title: "Drag me".into(),
                project: "tally".into(),
                bg: 0x272e3d,
                border: 0x34d399,
                text: 0xe8ebf2,
                muted: 0x9aa5b8,
                font_body_sm: 13.0,
                font_body_sm_lh: 18.0,
                font_caption: 12.0,
                font_caption_lh: 16.0,
                reduce_motion: true,
                lean: 0.0,
                shared_lean: None,
                position: point(px(500.0), px(400.0)),
            })
        })
        .expect("window ghost harus terbuka");
    let handle: gpui::AnyWindowHandle = ghost.into();
    cx.run_until_parked();

    // Piksel paling kanan berwarna latar kartu (card_hover 39,48,61 ± toleransi).
    let rightmost_card_pixel = |img: &image::RgbaImage| -> u32 {
        let mut max_x = 0u32;
        for y in 0..img.height() {
            for x in 0..img.width() {
                let p = img.get_pixel(x, y).0;
                if (p[0] as i32 - 39).abs() <= 12
                    && (p[1] as i32 - 48).abs() <= 12
                    && (p[2] as i32 - 61).abs() <= 12
                    && x > max_x
                {
                    max_x = x;
                }
            }
        }
        max_x
    };

    let x_neutral = rightmost_card_pixel(
        &cx.capture_screenshot(handle).expect("screenshot netral"),
    );

    // Kursor bergerak cepat ke kiri (lean negatif): kartu tertinggal ke kanan.
    let _ = ghost.update(&mut cx, |this, _, cx| {
        this.lean = -18.0;
        cx.notify();
    });
    let x_moving_left = rightmost_card_pixel(
        &cx.capture_screenshot(handle).expect("screenshot lean kiri"),
    );

    // Kursor bergerak cepat ke kanan (lean positif): kartu tertinggal ke kiri.
    let _ = ghost.update(&mut cx, |this, _, cx| {
        this.lean = 18.0;
        cx.notify();
    });
    let x_moving_right = rightmost_card_pixel(
        &cx.capture_screenshot(handle).expect("screenshot lean kanan"),
    );

    assert!(
        x_moving_left > x_neutral + 10,
        "bergerak kiri: kartu harus tertinggal ke kanan (x={x_moving_left} vs netral {x_neutral})"
    );
    assert!(
        x_moving_right + 10 < x_neutral,
        "bergerak kanan: kartu harus tertinggal ke kiri (x={x_moving_right} vs netral {x_neutral})"
    );
}

#[gpui::test]
fn drag_card_to_another_column_highlights_target_and_drops(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton, point, px};

    cx.update(|cx| gpui_kit::init(cx));
    let (view, cx) = cx.add_window_view(|_, cx| {
        let mut settings = crate::app::settings::Settings::default();
        settings.reduce_motion = true;
        TallyApp::new(AppState::new(seed_notes(), settings, true), cx)
    });

    let card = cx.debug_bounds("note-card-3").expect("kartu note 3");
    let start = card.center();
    let todo = cx.debug_bounds("column-1").expect("kolom Todo");
    let done = cx.debug_bounds("column-3").expect("kolom Done");

    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();

    // Lewati threshold drag, lalu pindah ke tengah kolom Todo.
    cx.simulate_mouse_move(
        point(start.x + px(24.0), start.y),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.run_until_parked();
    cx.simulate_mouse_move(todo.center(), MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_move(
        point(todo.center().x + px(8.0), todo.center().y),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.run_until_parked();

    // Kartu asal (dan kartu lain di barisan yang sama) tetap terlihat.
    let source_during = cx
        .debug_bounds("note-card-3")
        .expect("kartu asal harus tetap terlihat saat drag");
    assert_eq!(
        source_during.origin, card.origin,
        "kartu asal tidak boleh hilang atau berpindah"
    );

    let (drag_over, dragging, ghost_lean) = view.read_with(cx, |this, _| {
        (
            this.state.drag_over,
            this.state.dragging_note,
            this.drag_lean.get(),
        )
    });
    assert_eq!(drag_over, Some(Status::Todo));
    assert_eq!(dragging, Some(3));
    assert_ne!(ghost_lean, 0.0, "lean ghost harus ter-update selama drag");

    // Pindah ke kolom Done: highlight drop target ikut pindah.
    cx.simulate_mouse_move(done.center(), MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |this, _| this.state.drag_over),
        Some(Status::Done)
    );

    // Drop di Done.
    cx.simulate_mouse_up(done.center(), MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    let (status, drag_over, dragging) = view.read_with(cx, |this, _| {
        (
            this.state.note(3).expect("note 3").status,
            this.state.drag_over,
            this.state.dragging_note,
        )
    });
    assert_eq!(status, Status::Done);
    assert_eq!(drag_over, None);
    assert_eq!(dragging, None);
}

#[test]
fn slide_offset_travels_across_and_settles() {
    // Ke RTL: mulai satu lebar sidebar di luar tepi kanan, berakhir 0.
    assert_eq!(super::slide_offset(true, 0.0, 260.0), 260.0);
    assert_eq!(super::slide_offset(true, 0.5, 260.0), 130.0);
    assert_eq!(super::slide_offset(true, 1.0, 260.0), 0.0);
    // Kembali ke LTR: mulai di luar tepi kiri.
    assert_eq!(super::slide_offset(false, 0.0, 260.0), -260.0);
    assert_eq!(super::slide_offset(false, 1.0, 260.0), 0.0);
}

#[test]
fn slide_offset_body_sweep_has_opposite_sign() {
    // Body memakai travel negatif: saat ke RTL mulai bergeser ke kiri.
    assert_eq!(super::slide_offset(true, 0.0, -16.0), -16.0);
    assert_eq!(super::slide_offset(false, 0.0, -16.0), 16.0);
    assert_eq!(super::slide_offset(true, 1.0, -16.0), 0.0);
}

#[test]
fn sidebar_slide_uses_margin_right_when_rtl() {
    // RTL: margin-right negatif di awal (sidebar di luar tepi kanan),
    // meluncur ke kiri masuk slot kanan -> 0.
    assert_eq!(super::sidebar_slide(true, 0.0), (true, -260.0));
    assert_eq!(super::sidebar_slide(true, 0.5), (true, -130.0));
    assert_eq!(super::sidebar_slide(true, 1.0), (true, 0.0));
    // LTR: margin-left negatif di awal (di luar tepi kiri), meluncur ke kanan.
    assert_eq!(super::sidebar_slide(false, 0.0), (false, -260.0));
    assert_eq!(super::sidebar_slide(false, 0.5), (false, -130.0));
    assert_eq!(super::sidebar_slide(false, 1.0), (false, 0.0));
}

#[gpui::test]
fn switching_to_arabic_flips_rtl_and_updates_input_placeholders(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);

    let transitions_at_start = view.read_with(cx, |this, _| this.state.direction_transition);
    assert!(!view.read_with(cx, |this, _| this.state.palette().rtl));

    view.update(cx, |this, cx| this.set_language(Language::Arabic, cx));

    let (rtl, board, transitions, search_entity, project_entity) =
        view.read_with(cx, |this, _| {
            (
                this.state.palette().rtl,
                this.state.strings().dashboard.to_string(),
                this.state.direction_transition,
                this.search_input.clone(),
                this.project_input.clone(),
            )
        });
    let search_placeholder = search_entity.read_with(cx, |i, _| i.placeholder.clone());
    let project_placeholder = project_entity.read_with(cx, |i, _| i.placeholder.clone());
    assert!(rtl);
    assert_eq!(board, "لوحة المعلومات");
    assert_eq!(transitions, transitions_at_start + 1);
    assert_eq!(search_placeholder, "اكتب للبحث في كل الملاحظات…");
    assert_eq!(project_placeholder, "مثال: موقع");

    // Indonesia (LTR lagi): arah kembali, animasi arah bermain sekali lagi.
    view.update(cx, |this, cx| this.set_language(Language::Indonesian, cx));
    let (rtl, board) = view.read_with(cx, |this, _| {
        (this.state.palette().rtl, this.state.strings().dashboard.to_string())
    });
    assert!(!rtl);
    assert_eq!(board, "Dashboard");
}

#[gpui::test]
fn project_view_is_kanban_only_without_dashboard_cards(cx: &mut TestAppContext) {
    // Klik proyek membuka kanbannya saja: tidak ada kartu/chart dashboard.
    // Chart & kartu ringkasan hanya tampil di Dashboard global.
    let (view, cx) = setup(cx);

    view.update(cx, |this, cx| {
        let first_project = this.state.projects()[0].0.clone();
        this.state.project_filter = Some(first_project);
        this.state.set_view(View::Kanban);
        cx.notify();
    });
    cx.run_until_parked();

    assert!(
        cx.debug_bounds("column-1").is_some(),
        "kolom kanban harus tampil di view proyek"
    );
    assert!(
        cx.debug_bounds("dash-card-kpi-progress").is_none(),
        "kartu KPI dashboard tidak boleh tampil di kanban proyek"
    );
    assert!(
        cx.debug_bounds("dash-card-dash-status").is_none(),
        "chart status dashboard tidak boleh tampil di kanban proyek"
    );

    // Dashboard global: kartu & chart tampil lagi, filter dibersihkan.
    view.update(cx, |this, cx| {
        this.state.project_filter = None;
        this.state.set_view(View::Dashboard);
        cx.notify();
    });
    cx.run_until_parked();

    assert!(cx.debug_bounds("dash-card-dash-status").is_some());
    assert!(cx.debug_bounds("dash-card-kpi-progress").is_some());
}

/// Kirim satu event scroll (trackpad/roda) ke window headless.
fn headless_scroll(
    cx: &mut gpui::HeadlessAppContext,
    handle: gpui::AnyWindowHandle,
    position: gpui::Point<gpui::Pixels>,
    delta: gpui::Point<gpui::Pixels>,
) {
    use gpui::InputEvent as _;

    let event = gpui::ScrollEvent {
        position,
        delta: gpui::ScrollDelta::Pixels(delta),
        modifiers: gpui::Modifiers::default(),
        touch_phase: gpui::TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    };
    cx.update_window(handle, |_, window, cx| {
        let _ = window.dispatch_event(event.to_platform_input(), cx);
    })
    .expect("dispatch scroll headless");
    cx.run_until_parked();
}

/// Jumlah piksel yang berbeda antar dua screenshot.
fn changed_pixels(a: &image::RgbaImage, b: &image::RgbaImage) -> usize {
    a.pixels().zip(b.pixels()).filter(|(l, r)| l != r).count()
}

/// Modal terbuka harus mengunci scroll halaman di belakangnya.
#[test]
fn project_modal_blocks_scrolling_the_page_behind_it() {
    use gpui::{point, px};

    let mut cx = headless_cx();
    cx.update(|cx| gpui_kit::init(cx));
    let mut settings = crate::app::settings::Settings::default();
    settings.reduce_motion = true;
    let view = cx
        .open_window(gpui::size(px(1280.0), px(700.0)), |_, cx| {
            cx.new(|cx| TallyApp::new(AppState::new(seed_notes(), settings, true), cx))
        })
        .expect("window headless");
    let handle: gpui::AnyWindowHandle = view.into();
    cx.run_until_parked();

    // Kanban: kolom kartu lebih tinggi dari window, jadi area ini bisa
    // di-scroll — dan titik ujinya di luar panel modal.
    let _ = view.update(&mut cx, |this, _, cx| {
        this.state.set_view(View::Kanban);
        cx.notify();
    });
    cx.run_until_parked();

    let at = point(px(430.0), px(640.0));
    let delta = point(px(0.0), px(-220.0));

    let before = cx.capture_screenshot(handle).expect("screenshot awal");
    headless_scroll(&mut cx, handle, at, delta);
    let scrolled = cx.capture_screenshot(handle).expect("screenshot setelah scroll");
    let moved = changed_pixels(&before, &scrolled);
    assert!(
        moved > 200,
        "tanpa modal, scroll harus menggeser kolom kanban (piksel berubah: {moved})"
    );

    let _ = view.update(&mut cx, |this, window, cx| this.open_project_modal(window, cx));
    cx.run_until_parked();
    let locked_before = cx.capture_screenshot(handle).expect("screenshot modal");
    headless_scroll(&mut cx, handle, at, delta);
    let locked_after = cx
        .capture_screenshot(handle)
        .expect("screenshot modal setelah scroll");
    assert_eq!(
        changed_pixels(&locked_before, &locked_after),
        0,
        "selama modal terbuka, konten di belakangnya tidak boleh ikut bergerak"
    );
}

/// Klik pada field nama proyek harus memindahkan fokus ke input dan
/// memunculkan caret, lalu ketikan langsung masuk ke field.
#[gpui::test]
fn project_name_field_focuses_on_click_and_shows_a_caret(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};

    let (view, cx) = setup(cx);
    view.update_in(cx, |this, window, cx| this.open_project_modal(window, cx));
    cx.run_until_parked();

    // Pindahkan fokus ke root dulu supaya klik field benar-benar diuji.
    view.update_in(cx, |this, window, cx| {
        let root = this.focus_handle.clone();
        window.focus(&root, cx);
    });
    let focused = view.update_in(cx, |this, window, cx| {
        this.project_input.read(cx).focus_handle.is_focused(window)
    });
    assert!(!focused, "field tidak boleh fokus sebelum diklik");

    let field = cx
        .debug_bounds("project-name-field")
        .expect("field nama proyek harus dirender");
    // Klik di padding kiri field, bukan di teks — seluruh kotak input harus
    // memfokuskan field, bukan hanya bagian teksnya.
    let at = gpui::point(field.origin.x + gpui::px(4.0), field.center().y);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();

    let focused = view.update_in(cx, |this, window, cx| {
        this.project_input.read(cx).focus_handle.is_focused(window)
    });
    assert!(focused, "klik field harus memfokuskan input");
    assert!(
        cx.debug_bounds("text-input-caret").is_some(),
        "caret harus terlihat setelah field difokuskan"
    );

    cx.simulate_keystrokes("h e l l o");
    let input = view.read_with(cx, |this, _| this.project_input.clone());
    assert_eq!(
        input.read_with(cx, |input, _| input.content().to_string()),
        "hello",
        "ketikan harus masuk ke field yang baru diklik"
    );
}
