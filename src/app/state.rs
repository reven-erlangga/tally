//! State aplikasi. Dimiliki root entity `TallyApp`; views hanya membaca dan
//! memanggil aksi di sini lewat listener GPUI.

use std::collections::HashMap;

use crate::app::settings::Settings;
use crate::features::vault::activity::{Activity, ActivityKind};
use crate::features::vault::note::{Note, Project, Status};
use crate::shared::project_icons;
use crate::shared::theme::ThemePalette;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// Ringkasan global: KPI, chart status, kartu proyek & aktivitas.
    Dashboard,
    /// Kanban saja, tanpa chart/kartu: satu proyek (atau semua) terfilter.
    /// Klik proyek di sidebar / kartu proyek membuka view ini.
    Kanban,
    Editor,
    Settings,
}

/// Ringkasan satu proyek untuk kartu "Projects" di dashboard.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectSummary {
    pub name: String,
    pub total: usize,
    pub done: usize,
    pub color_index: usize,
    pub icon_index: usize,
}

impl ProjectSummary {
    /// Persentase catatan berstatus Done (0–100).
    pub fn percent(&self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            self.done as f32 / self.total as f32 * 100.0
        }
    }

    /// Persentase bulat untuk ditampilkan, mis. "50%".
    pub fn percent_label(&self) -> String {
        format!("{:.0}%", self.percent().round())
    }
}

/// Siklus hidup modal: Closed → Open → Closing (animasi keluar) → Closed.
/// `generation` membedakan animasi tiap buka/tutup dan membatalkan timer
/// close yang sudah tidak relevan saat modal dibuka ulang.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModalPhase {
    #[default]
    Closed,
    Open,
    Closing,
}

#[derive(Debug)]
pub struct AppState {
    pub notes: Vec<Note>,
    pub view: View,
    pub selected_note: Option<u64>,
    /// `None` = semua project.
    pub project_filter: Option<String>,
    /// `None` = semua tag.
    pub tag_filter: Option<String>,
    /// Note yang sedang diangkat (drag-and-drop). Kartu aslinya tetap
    /// terlihat di kolom asal; nilai ini hanya menandai sumber drag.
    pub dragging_note: Option<u64>,
    /// Kolom yang sedang berada di bawah kursor saat drag-and-drop,
    /// untuk highlight animasi drop target.
    pub drag_over: Option<Status>,
    /// Dinaikkan setiap kolom mulai/berhenti menjadi drop target —
    /// kunci animasi outline kolom (fade in saat masuk, fade out saat keluar).
    pub drag_highlight_gen: [u64; 4],
    /// Riwayat aktivitas terbaru (paling baru di indeks 0) untuk dashboard.
    pub activities: Vec<Activity>,
    pub settings: Settings,
    /// Tema OS saat ini (di-update observer saat berubah di luar aplikasi).
    pub system_dark: bool,
    /// Dinaikkan setiap halaman berganti — kunci animasi transisi halaman.
    pub page_transition: u64,
    /// Dinaikkan setiap arah teks (LTR↔RTL) berubah — kunci animasi flip arah.
    pub direction_transition: u64,
    pub projects_list: Vec<Project>,
    pub search_phase: ModalPhase,
    pub search_generation: u64,
    pub search_selected: usize,
    pub project_phase: ModalPhase,
    pub project_generation: u64,
    pub project_color_selected: usize,
    /// Indeks ikon terpilih di pemilih ikon modal "New project".
    pub project_icon_selected: usize,
    /// Siklus hidup panel pemilih ikon (dropdown di dalam modal).
    pub project_icon_panel: ModalPhase,
    /// Kunci animasi buka/tutup panel ikon.
    pub project_icon_generation: u64,
    pub project_error: Option<String>,
    /// Folder vault di disk; `None` = mode in-memory (tests & fallback),
    /// semua mutasi melewati disk. Di-set saat startup oleh `main`.
    pub vault: Option<std::path::PathBuf>,
    next_id: u64,
}

impl AppState {
    pub fn new(notes: Vec<Note>, settings: Settings, system_dark: bool) -> Self {
        let next_id = notes.iter().map(|n| n.id).max().unwrap_or(0) + 1;
        // Registri project awal diturunkan dari notes yang ada.
        let mut projects_list: Vec<Project> = Vec::new();
        for note in &notes {
            if !projects_list.iter().any(|p| p.name == note.project) {
                projects_list.push(Project {
                    color_index: ThemePalette::project_color_index_for_name(&note.project),
                    name: note.project.clone(),
                    icon_index: project_icons::DEFAULT_ICON_INDEX,
                });
            }
        }
        projects_list.sort_by(|a, b| a.name.cmp(&b.name));
        let activities = crate::features::vault::data::seed_activities(&notes);
        Self {
            notes,
            view: View::Dashboard,
            selected_note: None,
            project_filter: None,
            tag_filter: None,
            dragging_note: None,
            drag_over: None,
            drag_highlight_gen: [0; 4],
            activities,
            settings,
            system_dark,
            page_transition: 0,
            direction_transition: 0,
            projects_list,
            search_phase: ModalPhase::Closed,
            search_generation: 0,
            search_selected: 0,
            project_phase: ModalPhase::Closed,
            project_generation: 0,
            project_color_selected: 0,
            project_icon_selected: project_icons::DEFAULT_ICON_INDEX,
            project_icon_panel: ModalPhase::Closed,
            project_icon_generation: 0,
            project_error: None,
            vault: None,
            next_id,
        }
    }

    /// Pasang folder vault — setelah ini setiap mutasi note/project
    /// ditulis ke disk (lihat `persist_note`/`persist_projects`).
    pub fn set_vault(&mut self, root: std::path::PathBuf) {
        self.vault = Some(root);
    }

    /// Path vault untuk UI (header & Settings): diringkas `~/…` bila
    /// di dalam HOME, selain itu path penuh.
    pub fn vault_display(&self) -> String {
        let root = self
            .vault
            .clone()
            .unwrap_or_else(crate::app::settings::default_vault_root);
        if let Ok(home) = std::env::var("HOME") {
            if let Ok(rest) = root.strip_prefix(&home) {
                let rest = rest.to_string_lossy();
                return if rest.is_empty() {
                    "~".to_string()
                } else {
                    format!("~/{}", rest.trim_start_matches('/'))
                };
            }
        }
        root.display().to_string()
    }

    /// Tulis satu note ke file `.md`-nya. Note baru (`file` kosong)
    /// diberi nama file dari judul. Gagal tulis tidak memutus alur
    /// aplikasi — dicatat ke stderr (vault bisa read-only).
    fn persist_note(&mut self, id: u64) {
        let Some(root) = self.vault.clone() else {
            return;
        };
        let Some(index) = self.notes.iter().position(|n| n.id == id) else {
            return;
        };
        if let Err(error) = crate::features::vault::storage::save_note(&root, &mut self.notes[index])
        {
            eprintln!(
                "tally: gagal menyimpan {}: {error}",
                self.notes[index].title
            );
        }
    }

    /// Tulis registry project (`.tally/projects.json`); tanpa vault = no-op.
    fn persist_projects(&self) {
        let Some(root) = &self.vault else { return };
        if let Err(error) =
            crate::features::vault::storage::save_projects(root, &self.projects_list)
        {
            eprintln!("tally: gagal menyimpan projects.json: {error}");
        }
    }

    /// Indeks warna project: pilihan user bila terdaftar, hash nama bila belum.
    pub fn project_color_index(&self, name: &str) -> usize {
        self.projects_list
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.color_index)
            .unwrap_or_else(|| ThemePalette::project_color_index_for_name(name))
    }

    /// Indeks ikon project: pilihan user bila terdaftar, `Folder` bila belum
    /// (proyek yang diturunkan dari notes lama).
    pub fn project_icon_index(&self, name: &str) -> usize {
        self.projects_list
            .iter()
            .find(|p| p.name == name)
            .map(|p| project_icons::clamp_index(p.icon_index))
            .unwrap_or(project_icons::DEFAULT_ICON_INDEX)
    }

    /// Ikon siap-render untuk sebuah project.
    pub fn project_icon(&self, name: &str) -> gpui_icons::LucideIcon {
        project_icons::icon_at(self.project_icon_index(name))
    }

    /// Daftarkan project baru (boleh kosong, tanpa kartu). Nama kosong atau
    /// duplikat (tidak case-sensitive) ditolak. Warna dan ikon diambil dari
    /// pilihan user di modal; indeks di luar rentang dinormalisasi.
    pub fn create_project(&mut self, name: &str, color_index: usize, icon_index: usize) -> bool {
        let name = name.trim();
        if name.is_empty() {
            return false;
        }
        let exists = self.projects_list.iter().any(|p| p.name.eq_ignore_ascii_case(name))
            || self.notes.iter().any(|n| n.project.eq_ignore_ascii_case(name));
        if exists {
            return false;
        }
        let name = name.to_string();
        self.projects_list.push(Project {
            name: name.clone(),
            color_index: color_index % 6,
            icon_index: project_icons::clamp_index(icon_index),
        });
        self.push_activity(Activity {
            kind: ActivityKind::ProjectCreated,
            note: String::new(),
            project: name.clone(),
            from: None,
            to: None,
            at: "now".to_string(),
        });
        self.project_filter = Some(name);
        self.tag_filter = None;
        self.persist_projects();
        true
    }

    /// Catat satu aktivitas baru di depan linimasa; simpan 24 terbaru.
    fn push_activity(&mut self, activity: Activity) {
        self.activities.insert(0, activity);
        self.activities.truncate(24);
    }

    /// Katalog string UI untuk bahasa aktif.
    pub fn strings(&self) -> &'static crate::shared::i18n::Strings {
        crate::shared::i18n::resolve(self.settings.language)
    }

    /// True selama ada overlay modal di layar (project atau pencarian).
    /// Dipakai views untuk mematikan scroll konten di belakang modal.
    pub fn modal_open(&self) -> bool {
        self.project_phase != ModalPhase::Closed || self.search_phase != ModalPhase::Closed
    }

    /// Palet tema efektif dari settings aktif (termasuk arah teks).
    pub fn palette(&self) -> ThemePalette {
        let mut palette = ThemePalette::resolve(
            self.settings.theme,
            self.settings.accent,
            self.settings.font_size.scale(),
            self.system_dark,
        );
        palette.rtl = self.settings.language.is_rtl();
        palette
    }

    pub fn note(&self, id: u64) -> Option<&Note> {
        self.notes.iter().find(|n| n.id == id)
    }

    pub fn note_mut(&mut self, id: u64) -> Option<&mut Note> {
        self.notes.iter_mut().find(|n| n.id == id)
    }

    pub fn selected(&self) -> Option<&Note> {
        self.selected_note.and_then(|id| self.note(id))
    }

    fn passes_filter(&self, note: &Note) -> bool {
        self.project_filter.as_ref().is_none_or(|p| &note.project == p)
            && self.tag_filter.as_ref().is_none_or(|t| note.tags.contains(t))
    }

    /// Jumlah notes terlihat, tanpa alokasi vec.
    pub fn visible_count(&self) -> usize {
        self.notes.iter().filter(|n| self.passes_filter(n)).count()
    }

    /// (nama project, jumlah note, indeks warna) terurut abjad — untuk
    /// sidebar. Project kosong yang baru dibuat tetap muncul dengan count 0.
    pub fn projects(&self) -> Vec<(String, usize, usize)> {
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for note in &self.notes {
            *counts.entry(note.project.as_str()).or_default() += 1;
        }
        let mut projects: Vec<(String, usize, usize)> = self
            .projects_list
            .iter()
            .map(|p| {
                (
                    p.name.clone(),
                    counts.get(p.name.as_str()).copied().unwrap_or(0),
                    p.color_index,
                )
            })
            .collect();
        for (name, count) in counts {
            if !projects.iter().any(|(n, _, _)| n.as_str() == name) {
                projects.push((
                    name.to_string(),
                    count,
                    ThemePalette::project_color_index_for_name(name),
                ));
            }
        }
        projects.sort_by(|a, b| a.0.cmp(&b.0));
        projects
    }

    /// (nama tag, jumlah note) terurut abjad — untuk sidebar.
    pub fn tags(&self) -> Vec<(String, usize)> {
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for note in &self.notes {
            for tag in &note.tags {
                *counts.entry(tag.as_str()).or_default() += 1;
            }
        }
        let mut tags: Vec<(String, usize)> =
            counts.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        tags.sort_by(|a, b| a.0.cmp(&b.0));
        tags
    }

    /// Ringkasan seluruh proyek (termasuk proyek kosong) untuk kartu Projects
    /// di dashboard: total catatan dan yang sudah selesai per proyek.
    pub fn project_summaries(&self) -> Vec<ProjectSummary> {
        self.projects()
            .into_iter()
            .map(|(name, total, color_index)| {
                let done = self
                    .notes
                    .iter()
                    .filter(|n| n.project == name && n.status == Status::Done)
                    .count();
                let icon_index = self.project_icon_index(&name);
                ProjectSummary {
                    name,
                    total,
                    done,
                    color_index,
                    icon_index,
                }
            })
            .collect()
    }

    /// (selesai, total) catatan yang sedang terlihat (mengikuti filter).
    pub fn visible_progress(&self) -> (usize, usize) {
        let mut done = 0;
        let mut total = 0;
        for note in self.notes.iter().filter(|n| self.passes_filter(n)) {
            total += 1;
            if note.status == Status::Done {
                done += 1;
            }
        }
        (done, total)
    }

    /// Jumlah catatan terlihat per status, urut `Status::ALL`.
    pub fn visible_status_counts(&self) -> [usize; 4] {
        let mut counts = [0usize; 4];
        for note in self.notes.iter().filter(|n| self.passes_filter(n)) {
            counts[note.status.idx()] += 1;
        }
        counts
    }

    /// Aktivitas terbaru (maksimal `limit`), ikut filter proyek aktif.
    pub fn recent_activities(&self, limit: usize) -> Vec<&Activity> {
        self.activities
            .iter()
            .filter(|a| {
                self.project_filter
                    .as_ref()
                    .is_none_or(|project| &a.project == project)
            })
            .take(limit)
            .collect()
    }

    /// Semua kolom board dalam sekali jalan: per status (urutan `Status::ALL`),
    /// daftar group project berisi note-note terurut project lalu id.
    /// Dipakai render board agar tidak memfilter+sort berulang per kolom.
    pub fn grouped_columns(&self) -> Vec<Vec<(String, Vec<&Note>)>> {
        let mut visible: Vec<&Note> = self
            .notes
            .iter()
            .filter(|n| self.passes_filter(n))
            .collect();
        visible.sort_by(|a, b| a.project.cmp(&b.project).then(a.id.cmp(&b.id)));

        let mut buckets: Vec<Vec<&Note>> = vec![Vec::new(), Vec::new(), Vec::new(), Vec::new()];
        for note in visible {
            buckets[note.status.idx()].push(note);
        }

        buckets
            .into_iter()
            .map(|notes| {
                let mut groups: Vec<(String, Vec<&Note>)> = Vec::new();
                for note in notes {
                    match groups.last_mut() {
                        Some((name, group)) if *name == note.project => group.push(note),
                        _ => groups.push((note.project.clone(), vec![note])),
                    }
                }
                groups
            })
            .collect()
    }

    /// Pindah halaman — menaikkan counter transisi agar animasi halaman
    /// selalu bermain ulang, bukan hanya saat pertama kali dibuka.
    pub fn set_view(&mut self, view: View) {
        if self.view != view {
            self.view = view;
            self.page_transition += 1;
        }
    }

    pub fn open_note(&mut self, id: u64) {
        self.selected_note = Some(id);
        self.set_view(View::Editor);
    }

    pub fn add_note(&mut self, status: Status) {
        let id = self.next_id;
        self.next_id += 1;
        let project = self
            .project_filter
            .clone()
            .unwrap_or_else(|| "inbox".to_string());
        let title = self.strings().untitled_note.to_string();
        self.notes.push(Note {
            id,
            title: title.clone(),
            content: "# Untitled\n\n- [ ] Langkah pertama".to_string(),
            status,
            priority: crate::features::vault::note::Priority::Medium,
            project: project.clone(),
            tags: Vec::new(),
            due: None,
            updated: "now".to_string(),
            file: String::new(),
            extra: Default::default(),
        });
        self.push_activity(Activity {
            kind: ActivityKind::Created,
            note: title,
            project,
            from: None,
            to: Some(status),
            at: "now".to_string(),
        });
        // Tetap di dashboard: kartu baru terpilih (berborder accent) agar user
        // melihat di mana kartu itu mendarat. Tag filter dibersihkan supaya
        // kartu baru selalu terlihat; klik kartunya untuk membuka editor.
        self.tag_filter = None;
        self.selected_note = Some(id);
        self.persist_note(id);
    }

    /// Ubah kolom drop-target aktif; generation kolom yang berubah
    /// statusnya dinaikkan agar animasi outline-nya bermain ulang.
    /// Mengembalikan `true` bila state berubah (pemanggil perlu me-render ulang).
    pub fn set_drag_over(&mut self, next: Option<Status>) -> bool {
        if self.drag_over == next {
            return false;
        }
        if let Some(prev) = self.drag_over {
            self.drag_highlight_gen[prev.idx()] += 1;
        }
        self.drag_over = next;
        if let Some(now) = next {
            self.drag_highlight_gen[now.idx()] += 1;
        }
        true
    }

    /// Tandai sebuah note mulai diangkat; tidak menyembunyikan kartu asal.
    pub fn begin_drag(&mut self, id: u64) {
        self.dragging_note = Some(id);
    }

    /// Akhiri status drag (drop maupun batal) dan matikan highlight kolom.
    pub fn end_drag(&mut self) -> bool {
        let had_note = self.dragging_note.take().is_some();
        let cleared_over = self.set_drag_over(None);
        had_note || cleared_over
    }

    pub fn move_note(&mut self, id: u64, status: Status) {
        self.dragging_note = None;
        self.set_drag_over(None);
        let Some(note) = self.note_mut(id) else {
            return;
        };
        let previous = note.status;
        let title = note.title.clone();
        let project = note.project.clone();
        note.status = status;
        note.updated = "now".to_string();
        if previous != status {
            let kind = if status == Status::Done {
                ActivityKind::Completed
            } else {
                ActivityKind::Moved
            };
            self.push_activity(Activity {
                kind,
                note: title,
                project,
                from: Some(previous),
                to: Some(status),
                at: "now".to_string(),
            });
        }
        self.persist_note(id);
    }

    /// Tambah blok Markdown baru di akhir konten note (toolbar insert blok).
    pub fn append_block(&mut self, note_id: u64, block: &str) {
        let Some(note) = self.note_mut(note_id) else {
            return;
        };
        let title = note.title.clone();
        let project = note.project.clone();
        if !note.content.ends_with("\n\n") {
            note.content.push_str("\n\n");
        }
        note.content.push_str(block);
        if !block.ends_with('\n') {
            note.content.push('\n');
        }
        note.updated = "now".to_string();
        self.push_activity(Activity {
            kind: ActivityKind::Edited,
            note: title,
            project,
            from: None,
            to: None,
            at: "now".to_string(),
        });
        self.persist_note(note_id);
    }

    pub fn toggle_task(&mut self, note_id: u64, line_idx: usize) {
        let Some(note) = self.note_mut(note_id) else {
            return;
        };
        let title = note.title.clone();
        let project = note.project.clone();
        let before = note
            .content
            .lines()
            .filter(|l| {
                let l = l.trim_start();
                l.starts_with("- [x]") || l.starts_with("- [X]")
            })
            .count();
        note.content = crate::features::vault::markdown::toggle_task(&note.content, line_idx);
        let after = note
            .content
            .lines()
            .filter(|l| {
                let l = l.trim_start();
                l.starts_with("- [x]") || l.starts_with("- [X]")
            })
            .count();
        if before != after {
            self.push_activity(Activity {
                kind: if after > before {
                    ActivityKind::TaskDone
                } else {
                    ActivityKind::TaskReopened
                },
                note: title,
                project,
                from: None,
                to: None,
                at: "now".to_string(),
            });
        }
        self.persist_note(note_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::settings::Settings;

    fn test_state() -> AppState {
        AppState::new(vec![], Settings::default(), true)
    }

    #[test]
    fn create_project_registers_empty_project_and_filters_to_it() {
        let mut state = test_state();
        assert!(state.create_project("  web-app  ", 3, 5));
        assert_eq!(state.project_filter.as_deref(), Some("web-app"));
        assert_eq!(state.project_color_index("web-app"), 3);
        let projects = state.projects();
        assert_eq!(projects, vec![("web-app".to_string(), 0, 3)]);
    }

    #[test]
    fn create_project_keeps_the_chosen_icon() {
        let mut state = test_state();
        assert!(state.create_project("website", 1, 2));
        assert_eq!(state.project_icon_index("website"), 2);
        assert_eq!(
            state.project_icon("website"),
            crate::shared::project_icons::icon_at(2)
        );
        // Kartu dashboard memakai ikon yang sama.
        let summary = state.project_summaries();
        assert_eq!(summary.len(), 1);
        assert_eq!(summary[0].icon_index, 2);
    }

    #[test]
    fn project_icon_defaults_to_folder_for_unknown_or_legacy_names() {
        let mut state = test_state();
        state.add_note(Status::Todo); // project "inbox" dari notes, tanpa entri eksplisit
        assert_eq!(
            state.project_icon_index("inbox"),
            crate::shared::project_icons::DEFAULT_ICON_INDEX
        );
        assert_eq!(
            state.project_icon("tidak-ada"),
            gpui_icons::LucideIcon::Folder
        );
    }

    #[test]
    fn create_project_normalises_out_of_range_colour_and_icon() {
        let mut state = test_state();
        let count = crate::shared::project_icons::ICON_COUNT;
        assert!(state.create_project("overflow", 7, count + 2));
        assert_eq!(state.project_color_index("overflow"), 1);
        assert_eq!(state.project_icon_index("overflow"), 2);
    }

    #[test]
    fn create_project_rejects_empty_and_duplicate_names() {
        let mut state = test_state();
        assert!(!state.create_project("   ", 0, 0));
        assert!(state.create_project("tally", 1, 0));
        assert!(!state.create_project("TALLY", 2, 0));
        assert_eq!(state.projects_list.len(), 1);
    }

    #[test]
    fn add_note_stays_on_board_and_selects_the_new_card() {
        let mut state = test_state();
        assert!(state.create_project("web-app", 0, 0));
        state.add_note(Status::Backlog);
        assert_eq!(state.view, View::Dashboard);
        let note = state.selected().expect("new note selected");
        assert_eq!(note.project, "web-app");
        assert_eq!(note.status, Status::Backlog);
    }

    #[test]
    fn move_note_changes_status_and_clears_drag_over() {
        let mut state = test_state();
        state.add_note(Status::Backlog);
        let id = state.selected().expect("selected").id;
        state.drag_over = Some(Status::Done);
        state.move_note(id, Status::Done);
        assert_eq!(state.note(id).expect("note").status, Status::Done);
        assert_eq!(state.drag_over, None);
    }

    #[test]
    fn set_view_only_counts_real_changes() {
        let mut state = test_state();
        let start = state.page_transition;
        state.set_view(View::Dashboard); // sudah di Board
        assert_eq!(state.page_transition, start);
        state.set_view(View::Settings);
        assert_eq!(state.page_transition, start + 1);
        state.set_view(View::Editor);
        assert_eq!(state.page_transition, start + 2);
    }

    #[test]
    fn open_note_switches_to_editor() {
        let mut state = test_state();
        state.add_note(Status::Todo);
        let id = state.selected().expect("selected").id;
        state.set_view(View::Dashboard);
        state.open_note(id);
        assert_eq!(state.view, View::Editor);
        assert_eq!(state.selected_note, Some(id));
    }

    #[test]
    fn filters_limit_visible_count() {
        let mut state = test_state();
        state.create_project("alpha", 0, 0);
        state.add_note(Status::Todo);
        state.create_project("beta", 1, 1);
        state.add_note(Status::Todo);
        state.project_filter = None; // create_project men-filter ke project baru
        assert_eq!(state.visible_count(), 2);
        state.project_filter = Some("alpha".to_string());
        assert_eq!(state.visible_count(), 1);
        state.project_filter = None;
        state.tag_filter = Some("tidak-ada".to_string());
        assert_eq!(state.visible_count(), 0);
    }

    #[test]
    fn set_drag_over_bumps_generation_only_on_change() {
        let mut state = test_state();
        state.set_drag_over(Some(Status::Todo));
        assert_eq!(state.drag_highlight_gen[Status::Todo.idx()], 1);
        state.set_drag_over(Some(Status::Todo)); // tidak berubah
        assert_eq!(state.drag_highlight_gen[Status::Todo.idx()], 1);
        state.set_drag_over(Some(Status::Done));
        assert_eq!(state.drag_highlight_gen[Status::Todo.idx()], 2);
        assert_eq!(state.drag_highlight_gen[Status::Done.idx()], 1);
        state.set_drag_over(None);
        assert_eq!(state.drag_highlight_gen[Status::Done.idx()], 2);
        assert_eq!(state.drag_over, None);
    }

    #[test]
    fn append_block_separates_with_blank_line() {
        let mut state = test_state();
        state.add_note(Status::Todo);
        let id = state.selected().expect("selected").id;
        state.append_block(id, "- [ ] baru");
        let content = state.note(id).expect("note").content.clone();
        assert!(content.contains("\n\n- [ ] baru\n"), "isi: {content:?}");
    }

    // --- Integrasi vault: mutasi → disk → load ulang ---

    /// State dengan vault nyata di folder sementara (bukan `~/tally`).
    fn vault_state(root: &std::path::Path) -> AppState {
        let (notes, projects) =
            crate::features::vault::storage::load(root).expect("load vault");
        let mut state = AppState::new(notes, Settings::default(), true);
        for project in projects {
            if let Some(existing) = state
                .projects_list
                .iter_mut()
                .find(|p| p.name == project.name)
            {
                *existing = project;
            } else {
                state.projects_list.push(project);
            }
        }
        state.set_vault(root.to_path_buf());
        state
    }

    #[test]
    fn add_note_writes_a_md_file_to_the_vault() {
        let dir = tempfile::tempdir().expect("vault sementara");
        let mut state = vault_state(dir.path());
        state.create_project("website", 2, 1);
        state.add_note(Status::Todo);

        let files: Vec<_> = std::fs::read_dir(dir.path())
            .expect("baca vault")
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "md"))
            .collect();
        assert_eq!(files.len(), 1, "catatan baru harus jadi satu file .md");
        let raw = std::fs::read_to_string(&files[0]).expect("baca file");
        assert!(raw.starts_with("---\n"), "punya frontmatter: {raw:?}");
        assert!(raw.contains("status: todo"), "status tersimpan: {raw:?}");
        assert!(raw.contains("project: website"), "project: {raw:?}");

        // Load ulang dari disk → catatan yang sama terlihat lagi.
        let reloaded = vault_state(dir.path());
        assert_eq!(reloaded.notes.len(), 1);
        assert_eq!(reloaded.notes[0].project, "website");
        assert_eq!(reloaded.notes[0].status, Status::Todo);
    }

    #[test]
    fn move_note_and_toggle_task_persist_across_reload() {
        let dir = tempfile::tempdir().expect("vault sementara");
        let mut state = vault_state(dir.path());
        state.add_note(Status::Backlog);
        let id = state.selected().expect("selected").id;

        state.move_note(id, Status::Done);
        // Konten note baru: "# Untitled\n\n- [ ] Langkah pertama" → task di baris 2.
        state.toggle_task(id, 2);

        let reloaded = vault_state(dir.path());
        let note = &reloaded.notes[0];
        assert_eq!(note.status, Status::Done, "status pindah kolom ikut tersimpan");
        assert!(
            note.content.contains("- [x]"),
            "ceklik task ikut tersimpan: {:?}",
            note.content
        );
    }

    #[test]
    fn create_project_persists_the_registry() {
        let dir = tempfile::tempdir().expect("vault sementara");
        let mut state = vault_state(dir.path());
        assert!(state.create_project("client-x", 4, 3));

        let reloaded = vault_state(dir.path());
        let saved = reloaded
            .projects_list
            .iter()
            .find(|p| p.name == "client-x")
            .expect("project ada di registry");
        assert_eq!(saved.color_index, 4, "warna pilihan user bertahan");
        assert_eq!(saved.icon_index, 3, "ikon pilihan user bertahan");
        // Project tanpa kartu tetap hidup setelah restart.
        assert!(reloaded.projects().iter().any(|(n, _, _)| n == "client-x"));
    }

    #[test]
    fn mutations_without_a_vault_stay_in_memory() {
        // Mode lama (tests, fallback): tidak ada tulis-disk sama sekali.
        let mut state = test_state();
        state.add_note(Status::Todo);
        let id = state.selected().expect("selected").id;
        state.move_note(id, Status::Done);
        state.create_project("tanpa-vault", 0, 0);
        assert_eq!(state.vault, None);
        assert_eq!(state.notes.len(), 1);
    }

    #[test]
    fn vault_display_shortens_home_paths() {
        let mut state = test_state();
        let home = std::env::var("HOME").expect("HOME ada di test env");
        state.set_vault(std::path::PathBuf::from(&home).join("catatan"));
        assert_eq!(state.vault_display(), "~/catatan");

        state.set_vault(std::path::PathBuf::from(&home));
        assert_eq!(state.vault_display(), "~");

        // Path di luar HOME tampil penuh.
        state.set_vault(std::path::PathBuf::from("/srv/vault"));
        assert_eq!(state.vault_display(), "/srv/vault");
    }
}
