// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

//! "Why?" elaboration: a short explanation, in the learner's own words,
//! attached to a note and shown again with the answer in later reviews.
//!
//! If the settings name a field and the note's type has it, the explanation
//! is stored in that field, so it syncs to every Anki client. Otherwise it is
//! stored in the fork's side database, which requires no change to the note
//! type (changing a note type would force a one-way full sync).
//!
//! The API works with plain text; field storage converts to and from HTML.

use std::sync::LazyLock;

use regex::Regex;
use rusqlite::params;
use rusqlite::OptionalExtension;

use crate::prelude::*;
use crate::text::strip_html;

/// Maximum explanation length in characters, to keep the side database and
/// the answer view tidy.
pub(crate) const MAX_EXPLANATION_CHARS: usize = 5000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explanation {
    pub text: String,
    pub stored_in_field: bool,
}

impl Collection {
    pub fn maxpro_get_explanation(&mut self, nid: NoteId) -> Result<Explanation> {
        let note = self.storage.get_note(nid)?.or_not_found(nid)?;
        if let Some(idx) = self.explanation_field_index(&note)? {
            return Ok(Explanation {
                text: field_html_to_text(&note.fields()[idx]),
                stored_in_field: true,
            });
        }
        let text = self
            .maxpro_db()?
            .query_row(
                "select text from maxpro.explanations where note_id = ?",
                [nid.0],
                |row| row.get(0),
            )
            .optional()?
            .unwrap_or_default();
        Ok(Explanation {
            text,
            stored_in_field: false,
        })
    }

    /// Store the explanation; an empty text removes it.
    pub fn maxpro_set_explanation(&mut self, nid: NoteId, text: &str) -> Result<OpOutput<()>> {
        let text = text.trim();
        require!(
            text.chars().count() <= MAX_EXPLANATION_CHARS,
            "explanation is longer than {MAX_EXPLANATION_CHARS} characters"
        );
        let mut note = self.storage.get_note(nid)?.or_not_found(nid)?;
        if let Some(idx) = self.explanation_field_index(&note)? {
            note.set_field(idx, text_to_field_html(text))?;
            return self.update_note(&mut note);
        }
        self.maxpro_db()?;
        self.transact(Op::SkipUndo, |col| {
            let db = &col.storage.db;
            // an empty text is kept as a dated tombstone, so that the
            // deletion wins over older copies when devices share data
            db.execute(
                "insert or replace into maxpro.explanations (note_id, text, mtime, device)
                 values (?, ?, ?, '')",
                params![nid.0, text, TimestampSecs::now().0],
            )?;
            Ok(())
        })
    }

    fn explanation_field_index(&mut self, note: &Note) -> Result<Option<usize>> {
        let field_name = self.maxpro_settings().why_field_name;
        if field_name.is_empty() {
            return Ok(None);
        }
        let nt = self
            .get_notetype(note.notetype_id)?
            .or_not_found(note.notetype_id)?;
        Ok(nt
            .fields
            .iter()
            .position(|f| f.name.eq_ignore_ascii_case(&field_name)))
    }
}

static BR_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)<br\s*/?>|</div>\s*<div>").unwrap());

fn field_html_to_text(html: &str) -> String {
    let with_newlines = BR_TAG.replace_all(html, "\n");
    strip_html(&with_newlines).trim().to_string()
}

fn text_to_field_html(text: &str) -> String {
    htmlescape::encode_minimal(text).replace('\n', "<br>")
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::maxpro::settings::Settings;

    fn col_with_note() -> (Collection, NoteId) {
        let mut col = Collection::new();
        let note = NoteAdder::basic(&mut col).add(&mut col);
        (col, note.id)
    }

    #[test]
    fn explanation_defaults_to_empty_side_storage() {
        let (mut col, nid) = col_with_note();

        let explanation = col.maxpro_get_explanation(nid).unwrap();

        assert_eq!(
            explanation,
            Explanation {
                text: String::new(),
                stored_in_field: false
            }
        );
    }

    #[test]
    fn explanation_in_side_storage_round_trips_without_touching_note() {
        let (mut col, nid) = col_with_note();
        let before = col.storage.get_note(nid).unwrap().unwrap();

        col.maxpro_set_explanation(nid, "  because <ATP> & energy\nline 2 ")
            .unwrap();

        let explanation = col.maxpro_get_explanation(nid).unwrap();
        assert_eq!(explanation.text, "because <ATP> & energy\nline 2");
        assert!(!explanation.stored_in_field);
        assert_eq!(col.storage.get_note(nid).unwrap().unwrap(), before);
    }

    #[test]
    fn empty_explanation_removes_stored_text() {
        let (mut col, nid) = col_with_note();
        col.maxpro_set_explanation(nid, "old").unwrap();

        col.maxpro_set_explanation(nid, "   ").unwrap();

        assert_eq!(col.maxpro_get_explanation(nid).unwrap().text, "");
    }

    #[test]
    fn explanation_uses_named_field_when_note_type_has_it() {
        let (mut col, nid) = col_with_note();
        col.set_maxpro_settings(Settings {
            // Basic's second field; matching ignores case
            why_field_name: "back".into(),
            ..Default::default()
        })
        .unwrap();

        col.maxpro_set_explanation(nid, "a < b\nso").unwrap();

        let note = col.storage.get_note(nid).unwrap().unwrap();
        assert_eq!(note.fields()[1], "a &lt; b<br>so");
        let explanation = col.maxpro_get_explanation(nid).unwrap();
        assert_eq!(explanation.text, "a < b\nso");
        assert!(explanation.stored_in_field);
    }

    #[test]
    fn explanation_falls_back_to_side_storage_when_field_missing() {
        let (mut col, nid) = col_with_note();
        col.set_maxpro_settings(Settings {
            why_field_name: "Why".into(),
            ..Default::default()
        })
        .unwrap();

        col.maxpro_set_explanation(nid, "kept aside").unwrap();

        assert!(!col.maxpro_get_explanation(nid).unwrap().stored_in_field);
    }

    #[test]
    fn explanation_rejects_overlong_text_and_missing_notes() {
        let (mut col, nid) = col_with_note();
        let long = "x".repeat(MAX_EXPLANATION_CHARS + 1);

        let too_long = col.maxpro_set_explanation(nid, &long).unwrap_err();
        let missing = col.maxpro_get_explanation(NoteId(999)).unwrap_err();

        assert!(matches!(too_long, AnkiError::InvalidInput { .. }));
        assert!(matches!(missing, AnkiError::NotFound { .. }));
    }
}
