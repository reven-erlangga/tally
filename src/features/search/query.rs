//! Pencarian global atas semua note. Pure & terpisah dari UI.
//!
//! Query kosong mengembalikan semua note. Query berisi kata-kata yang
//! **semuanya** harus ditemukan (AND) di judul, project, tag, atau isi.
//! Skor: judul > tag > project > isi; snippet dari baris isi pertama
//! yang mengandung kata kunci, atau cuplikan isi bila tidak ada.

use crate::features::vault::note::Note;

#[derive(Clone, Debug)]
pub struct SearchHit {
    pub note_id: u64,
    pub score: i32,
    pub snippet: String,
}

pub fn search_notes(notes: &[Note], query: &str) -> Vec<SearchHit> {
    let terms: Vec<String> = query
        .to_lowercase()
        .split_whitespace()
        .map(str::to_string)
        .collect();

    if terms.is_empty() {
        return notes
            .iter()
            .map(|n| SearchHit {
                note_id: n.id,
                score: 0,
                snippet: n.excerpt(),
            })
            .collect();
    }

    let mut hits = Vec::new();
    for note in notes {
        let title = note.title.to_lowercase();
        let project = note.project.to_lowercase();
        let content = note.content.to_lowercase();
        let tags_joined = note.tags.join(" ").to_lowercase();

        let mut score = 0;
        let mut matched_all = true;
        for term in &terms {
            let in_title = title.contains(term.as_str());
            let in_tag = tags_joined.contains(term.as_str());
            let in_project = project.contains(term.as_str());
            let in_content = content.contains(term.as_str());
            if !(in_title || in_tag || in_project || in_content) {
                matched_all = false;
                break;
            }
            if in_title {
                score += 10;
            }
            if in_tag {
                score += 6;
            }
            if in_project {
                score += 5;
            }
            if in_content {
                score += content.matches(term.as_str()).count().min(5) as i32;
            }
        }
        if matched_all {
            hits.push(SearchHit {
                note_id: note.id,
                score,
                snippet: snippet_for(note, &terms),
            });
        }
    }

    hits.sort_by(|a, b| b.score.cmp(&a.score).then(a.note_id.cmp(&b.note_id)));
    hits
}

fn snippet_for(note: &Note, terms: &[String]) -> String {
    for line in note.content.lines() {
        let lower = line.to_lowercase();
        if terms.iter().any(|t| lower.contains(t.as_str())) {
            let trimmed = line.trim().trim_start_matches('#').trim();
            if trimmed.chars().count() > 100 {
                return format!("{}…", trimmed.chars().take(100).collect::<String>());
            }
            return trimmed.to_string();
        }
    }
    note.excerpt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::vault::note::{Note, Priority, Status};

    fn note(id: u64, title: &str, project: &str, tags: &[&str], content: &str) -> Note {
        Note {
            id,
            title: title.into(),
            content: content.into(),
            status: Status::Todo,
            priority: Priority::Medium,
            project: project.into(),
            tags: tags.iter().map(|t| t.to_string()).collect(),
            due: None,
            updated: "now".into(),
            file: String::new(),
            extra: Default::default(),
        }
    }

    #[test]
    fn empty_query_returns_all() {
        let notes = vec![note(1, "A", "p", &[], "x"), note(2, "B", "p", &[], "y")];
        assert_eq!(search_notes(&notes, "").len(), 2);
    }

    #[test]
    fn searches_title_content_tags_and_project() {
        let notes = vec![
            note(1, "Fix login", "auth", &["bug"], "redirect bermasalah"),
            note(2, "Catatan rapat", "portal", &["meeting"], "bahas login SSO"),
            note(3, "Lainnya", "portal", &[], "tidak relevan"),
        ];
        // "login": judul (10) > isi (1)
        let hits = search_notes(&notes, "login");
        assert_eq!(hits.iter().map(|h| h.note_id).collect::<Vec<_>>(), vec![1, 2]);
        // tag
        assert_eq!(search_notes(&notes, "bug").len(), 1);
        // project
        assert_eq!(search_notes(&notes, "portal").len(), 2);
        // AND: dua term harus sama-sama ada
        assert_eq!(search_notes(&notes, "login sso").len(), 1);
        assert_eq!(search_notes(&notes, "login meeting").len(), 1);
        assert_eq!(search_notes(&notes, "login xyz").len(), 0);
    }

    #[test]
    fn snippet_comes_from_matching_line() {
        let notes = vec![note(1, "Judul", "p", &[], "baris pertama\nbaris dengan KATA kunci")];
        let hits = search_notes(&notes, "kata kunci");
        assert!(hits[0].snippet.contains("KATA kunci"));
    }

    #[test]
    fn matching_is_case_insensitive_everywhere() {
        let notes = vec![note(1, "LOGIN Page", "AUTH", &["Bug"], "isi")];
        assert_eq!(search_notes(&notes, "login").len(), 1);
        assert_eq!(search_notes(&notes, "auth").len(), 1);
        assert_eq!(search_notes(&notes, "BUG").len(), 1);
    }

    #[test]
    fn title_match_falls_back_to_excerpt_snippet() {
        let notes = vec![note(1, "Judul Unik", "p", &[], "baris isi biasa")];
        let hits = search_notes(&notes, "unik");
        assert_eq!(hits[0].snippet, "baris isi biasa");
    }

    #[test]
    fn extra_whitespace_in_query_is_ignored() {
        let notes = vec![note(1, "alpha beta", "p", &[], "gamma")];
        assert_eq!(search_notes(&notes, "  alpha    beta  ").len(), 1);
    }
}
