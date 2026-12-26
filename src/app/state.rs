//! State aplikasi. Dimiliki root entity `TallyApp`; views hanya membaca dan
//! memanggil aksi di sini lewat listener GPUI.

use crate::app::settings::Settings;
use crate::features::vault::note::{Note, Project, Status};
use crate::shared::theme::ThemePalette;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Board,
    Editor,
    Settings,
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
    /// Kolom yang sedang berada di bawah kursor saat drag-and-drop,
    /// untuk highlight animasi drop target.
    pub drag_over: Option<Status>,
    pub settings: Settings,
    /// Tema OS saat ini (di-update observer saat berubah di luar aplikasi).
    pub system_dark: bool,
    /// Dinaikkan setiap halaman berganti — kunci animasi transisi halaman.
    pub page_transition: u64,
    pub projects_list: Vec<Project>,
    pub search_phase: ModalPhase,
    pub search_generation: u64,
    pub search_selected: usize,
    pub project_phase: ModalPhase,
    pub project_generation: u64,
    pub project_color_selected: usize,
    pub project_error: Option<String>,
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
                });
            }
        }
        projects_list.sort_by(|a, b| a.name.cmp(&b.name));
        Self {
            notes,
            view: View::Board,
            selected_note: None,
            project_filter: None,
            tag_filter: None,
            drag_over: None,
            settings,
            system_dark,
            page_transition: 0,
            projects_list,
            search_phase: ModalPhase::Closed,
            search_generation: 0,
            search_selected: 0,
            project_phase: ModalPhase::Closed,
            project_generation: 0,
            project_color_selected: 0,
            project_error: None,
            next_id,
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

    /// Daftarkan project baru (boleh kosong, tanpa kartu). Nama kosong atau
    /// duplikat (tidak case-sensitive) ditolak.
    pub fn create_project(&mut self, name: &str, color_index: usize) -> bool {
        let name = name.trim();
        if name.is_empty() {
            return false;
        }
        let exists = self.projects_list.iter().any(|p| p.name.eq_ignore_ascii_case(name))
            || self.notes.iter().any(|n| n.project.eq_ignore_ascii_case(name));
        if exists {
            return false;
        }
        self.projects_list.push(Project {
            name: name.to_string(),
            color_index: color_index % 6,
        });
        self.project_filter = Some(name.to_string());
        self.tag_filter = None;
        true
    }

    /// Palet tema efektif dari settings aktif.
    pub fn palette(&self) -> ThemePalette {
        ThemePalette::resolve(
            self.settings.theme,
            self.settings.accent,
            self.settings.font_size.scale(),
            self.system_dark,
        )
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
        let mut projects: Vec<(String, usize, usize)> = self
            .projects_list
            .iter()
            .map(|p| (p.name.clone(), 0, p.color_index))
            .collect();
        for note in &self.notes {
            match projects.iter_mut().find(|(name, _, _)| name == &note.project) {
                Some((_, count, _)) => *count += 1,
                None => projects.push((
                    note.project.clone(),
                    1,
                    ThemePalette::project_color_index_for_name(&note.project),
                )),
            }
        }
        projects.sort_by(|a, b| a.0.cmp(&b.0));
        projects
    }

    /// (nama tag, jumlah note) terurut abjad — untuk sidebar.
    pub fn tags(&self) -> Vec<(String, usize)> {
        let mut tags: Vec<(String, usize)> = Vec::new();
        for note in &self.notes {
            for tag in &note.tags {
                match tags.iter_mut().find(|(name, _)| name == tag) {
                    Some((_, count)) => *count += 1,
                    None => tags.push((tag.clone(), 1)),
                }
            }
        }
        tags.sort_by(|a, b| a.0.cmp(&b.0));
        tags
    }

    /// Notes terlihat pada satu kolom status, terurut per group/project.
    /// Filter langsung dari daftar notes (tanpa vec perantara per kolom).
    pub fn notes_in_status(&self, status: Status) -> Vec<&Note> {
        let mut notes: Vec<&Note> = self
            .notes
            .iter()
            .filter(|n| n.status == status && self.passes_filter(n))
            .collect();
        notes.sort_by(|a, b| a.project.cmp(&b.project).then(a.id.cmp(&b.id)));
        notes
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
        self.notes.push(Note {
            id,
            title: "Untitled note".to_string(),
            content: "# Untitled\n\n- [ ] Langkah pertama".to_string(),
            status,
            priority: crate::features::vault::note::Priority::Medium,
            project,
            tags: Vec::new(),
            due: None,
            updated: "now".to_string(),
        });
        // Tetap di board: kartu baru terpilih (berborder accent) agar user
        // melihat di mana kartu itu mendarat. Tag filter dibersihkan supaya
        // kartu baru selalu terlihat; klik kartunya untuk membuka editor.
        self.tag_filter = None;
        self.selected_note = Some(id);
    }

    pub fn move_note(&mut self, id: u64, status: Status) {
        self.drag_over = None;
        if let Some(note) = self.note_mut(id) {
            note.status = status;
            note.updated = "now".to_string();
        }
    }

    /// Tambah blok Markdown baru di akhir konten note (toolbar insert blok).
    pub fn append_block(&mut self, note_id: u64, block: &str) {
        if let Some(note) = self.note_mut(note_id) {
            if !note.content.ends_with("\n\n") {
                note.content.push_str("\n\n");
            }
            note.content.push_str(block);
            if !block.ends_with('\n') {
                note.content.push('\n');
            }
            note.updated = "now".to_string();
        }
    }

    pub fn toggle_task(&mut self, note_id: u64, line_idx: usize) {
        if let Some(note) = self.note_mut(note_id) {
            note.content = crate::features::vault::markdown::toggle_task(&note.content, line_idx);
        }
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
        assert!(state.create_project("  web-app  ", 3));
        assert_eq!(state.project_filter.as_deref(), Some("web-app"));
        assert_eq!(state.project_color_index("web-app"), 3);
        let projects = state.projects();
        assert_eq!(projects, vec![("web-app".to_string(), 0, 3)]);
    }

    #[test]
    fn create_project_rejects_empty_and_duplicate_names() {
        let mut state = test_state();
        assert!(!state.create_project("   ", 0));
        assert!(state.create_project("tally", 1));
        assert!(!state.create_project("TALLY", 2));
        assert_eq!(state.projects_list.len(), 1);
    }

    #[test]
    fn add_note_stays_on_board_and_selects_the_new_card() {
        let mut state = test_state();
        assert!(state.create_project("web-app", 0));
        state.add_note(Status::Backlog);
        assert_eq!(state.view, View::Board);
        let note = state.selected().expect("new note selected");
        assert_eq!(note.project, "web-app");
        assert_eq!(note.status, Status::Backlog);
    }
}
