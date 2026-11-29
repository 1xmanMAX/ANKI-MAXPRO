// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

//! Quick bulk creation: turn pasted text into question/answer items.
//!
//! Supported shapes, one card per line unless noted:
//! - `question :: answer`
//! - `question<TAB>answer`
//! - `term — definition` (also en dash, and a spaced hyphen ` - `)
//! - cloze lines containing `{{…}}`; bare `{{text}}` becomes `{{cN::text}}`
//! - `Q:`/`A:` (or `P:`/`R:`, `Pregunta:`/`Respuesta:`) blocks, where the
//!   answer may continue on the following lines
//! - bullet or numbered lists; a heading line ending in `:` followed by bullets
//!   without separators becomes one card whose answer is the list.

use std::fmt::Write;
use std::sync::Arc;

use anki_proto::maxpro::maxpro_bulk_item::Kind as BulkKind;

use crate::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulkItem {
    pub kind: BulkKind,
    pub front: String,
    pub back: String,
    /// 1-based line number where the item starts.
    pub line: u32,
}

impl BulkItem {
    fn new(kind: BulkKind, front: impl Into<String>, back: impl Into<String>, line: usize) -> Self {
        BulkItem {
            kind,
            front: front.into(),
            back: back.into(),
            line: line as u32,
        }
    }
}

/// Separators tried in order of precedence. The first one present (outside
/// cloze braces) wins, and the line is split at its first occurrence.
const SEPARATORS: &[&str] = &["::", "\t", " — ", " – ", " - "];

const QUESTION_PREFIXES: &[&str] = &["q:", "p:", "question:", "pregunta:"];
const ANSWER_PREFIXES: &[&str] = &["a:", "r:", "answer:", "respuesta:"];

pub fn parse_bulk_text(text: &str, keep_html: bool) -> Vec<BulkItem> {
    let lines: Vec<&str> = text.lines().map(|l| l.trim_end()).collect();
    let mut items = vec![];
    let mut idx = 0;
    while idx < lines.len() {
        let line = lines[idx].trim_start();
        let line_no = idx + 1;
        if line.is_empty() {
            idx += 1;
            continue;
        }

        if let Some(question) = strip_any_prefix(line, QUESTION_PREFIXES) {
            idx = parse_qa_block(&lines, idx, question, keep_html, &mut items);
            continue;
        }

        if let Some(heading) = list_heading(line) {
            let bullets = following_bullets(&lines, idx + 1);
            if !bullets.is_empty() && bullets.iter().any(|b| find_separator(b).is_some()) {
                // the heading only gives context to cards in the list below
                idx += 1;
                continue;
            }
            if !bullets.is_empty() {
                let mut back = String::from("<ul>");
                for bullet in &bullets {
                    write!(back, "<li>{}</li>", escape(bullet, keep_html)).unwrap();
                }
                back.push_str("</ul>");
                items.push(BulkItem::new(
                    BulkKind::Basic,
                    escape(heading, keep_html),
                    back,
                    line_no,
                ));
                idx += 1 + bullets.len();
                continue;
            }
        }

        items.push(parse_single_line(strip_bullet(line), line_no, keep_html));
        idx += 1;
    }
    items
}

/// Parse a Q:/A: block starting at `start`; returns the index of the next
/// unprocessed line.
fn parse_qa_block(
    lines: &[&str],
    start: usize,
    question: &str,
    keep_html: bool,
    items: &mut Vec<BulkItem>,
) -> usize {
    let mut idx = start + 1;
    let mut answer_lines: Vec<&str> = vec![];
    let mut found_answer = false;
    while idx < lines.len() {
        let line = lines[idx].trim();
        if !found_answer {
            if line.is_empty() {
                idx += 1;
                continue;
            }
            match strip_any_prefix(line, ANSWER_PREFIXES) {
                Some(answer) => {
                    found_answer = true;
                    answer_lines.push(answer);
                    idx += 1;
                    continue;
                }
                None => break,
            }
        }
        if line.is_empty() || strip_any_prefix(line, QUESTION_PREFIXES).is_some() {
            break;
        }
        answer_lines.push(line);
        idx += 1;
    }
    let front = escape(question, keep_html);
    let back = answer_lines
        .iter()
        .map(|l| escape(l, keep_html))
        .collect::<Vec<_>>()
        .join("<br>");
    let kind = if front.is_empty() || back.is_empty() {
        BulkKind::Invalid
    } else {
        BulkKind::Basic
    };
    items.push(BulkItem::new(kind, front, back, start + 1));
    idx
}

fn parse_single_line(line: &str, line_no: usize, keep_html: bool) -> BulkItem {
    let (front, back) = match find_separator(line) {
        Some((pos, sep)) => (line[..pos].trim(), line[pos + sep.len()..].trim()),
        None => (line.trim(), ""),
    };
    if has_cloze(front) {
        let text = normalize_cloze(&escape(front, keep_html));
        return BulkItem::new(BulkKind::Cloze, text, escape(back, keep_html), line_no);
    }
    let kind = if front.is_empty() || back.is_empty() {
        BulkKind::Invalid
    } else {
        BulkKind::Basic
    };
    BulkItem::new(
        kind,
        escape(front, keep_html),
        escape(back, keep_html),
        line_no,
    )
}

fn strip_any_prefix<'a>(line: &'a str, prefixes: &[&str]) -> Option<&'a str> {
    prefixes.iter().find_map(|prefix| {
        line.get(..prefix.len())
            .filter(|head| head.eq_ignore_ascii_case(prefix))
            .map(|_| line[prefix.len()..].trim())
    })
}

/// A heading line ends with ':' and contains no separator.
fn list_heading(line: &str) -> Option<&str> {
    let heading = line.strip_suffix(':')?;
    if heading.trim().is_empty() || find_separator(line).is_some() || is_bullet(line) {
        return None;
    }
    Some(heading.trim())
}

fn following_bullets<'a>(lines: &[&'a str], start: usize) -> Vec<&'a str> {
    lines[start..]
        .iter()
        .map(|l| l.trim())
        .take_while(|l| is_bullet(l))
        .map(strip_bullet)
        .collect()
}

fn is_bullet(line: &str) -> bool {
    strip_bullet(line).len() != line.len()
}

/// Remove a leading list marker such as "- ", "* ", "• ", "1. " or "2) ".
fn strip_bullet(line: &str) -> &str {
    for marker in ["- ", "* ", "+ ", "• ", "· "] {
        if let Some(rest) = line.strip_prefix(marker) {
            return rest.trim_start();
        }
    }
    let digits = line.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 && digits <= 3 {
        let rest = &line[digits..];
        if let Some(rest) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            return rest.trim_start();
        }
    }
    line
}

/// Find the highest-precedence separator outside `{{…}}` braces, returning
/// its byte offset.
fn find_separator(line: &str) -> Option<(usize, &'static str)> {
    let masked = mask_braces(line);
    SEPARATORS
        .iter()
        .find_map(|sep| masked.find(sep).map(|pos| (pos, *sep)))
}

/// Replace everything inside `{{…}}` with spaces (byte for byte), so that
/// separator searches skip cloze contents such as `{{c1::text}}`.
fn mask_braces(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(open) = rest.find("{{") {
        out.push_str(&rest[..open]);
        let after = &rest[open..];
        match after.find("}}") {
            Some(close) => {
                let end = close + 2;
                out.push_str(&"\u{1}".repeat(end));
                rest = &after[end..];
            }
            None => {
                out.push_str(after);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

fn has_cloze(text: &str) -> bool {
    text.find("{{")
        .map(|open| text[open + 2..].contains("}}"))
        .unwrap_or(false)
}

/// Convert bare `{{text}}` into numbered clozes, keeping existing `{{cN::…}}`
/// deletions and numbering the new ones after the highest existing number.
pub fn normalize_cloze(text: &str) -> String {
    let mut segments = vec![];
    let mut rest = text;
    let mut highest = 0;
    while let Some(open) = rest.find("{{") {
        let Some(close) = rest[open + 2..].find("}}") else {
            break;
        };
        let inner = &rest[open + 2..open + 2 + close];
        segments.push((&rest[..open], Some(inner)));
        if let Some(n) = existing_cloze_number(inner) {
            highest = highest.max(n);
        }
        rest = &rest[open + 2 + close + 2..];
    }
    segments.push((rest, None));

    let mut next = highest + 1;
    let mut out = String::with_capacity(text.len() + 8);
    for (before, inner) in segments {
        out.push_str(before);
        if let Some(inner) = inner {
            if existing_cloze_number(inner).is_some() {
                write!(out, "{{{{{inner}}}}}").unwrap();
            } else {
                write!(out, "{{{{c{next}::{}}}}}", inner.trim()).unwrap();
                next += 1;
            }
        }
    }
    out
}

fn existing_cloze_number(inner: &str) -> Option<u32> {
    let rest = inner
        .strip_prefix('c')
        .or_else(|| inner.strip_prefix('C'))?;
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() || !rest[digits.len()..].starts_with("::") {
        return None;
    }
    digits.parse().ok()
}

fn escape(text: &str, keep_html: bool) -> String {
    if keep_html {
        text.to_string()
    } else {
        htmlescape::encode_minimal(text)
    }
}

/// Note types and options used when adding bulk items.
pub struct AddBulkNotes {
    pub deck_id: DeckId,
    pub basic_notetype_id: NotetypeId,
    /// None to use the stock Cloze note type or the first cloze note type.
    pub cloze_notetype_id: Option<NotetypeId>,
    pub items: Vec<BulkItem>,
    pub tags: String,
}

impl Collection {
    /// Add one note per valid item, in a single undoable step. Returns the
    /// number of notes added.
    pub fn maxpro_add_bulk_notes(&mut self, req: AddBulkNotes) -> Result<OpOutput<usize>> {
        let label = self.tr.maxpro_bulk_add_undo().to_string();
        self.transact(Op::Custom(label), |col| col.add_bulk_notes_inner(req))
    }

    fn add_bulk_notes_inner(&mut self, req: AddBulkNotes) -> Result<usize> {
        self.get_deck(req.deck_id)?.or_not_found(req.deck_id)?;
        let valid: Vec<&BulkItem> = req
            .items
            .iter()
            .filter(|item| item.kind != BulkKind::Invalid)
            .collect();
        let needs_basic = valid.iter().any(|i| i.kind == BulkKind::Basic);
        let needs_cloze = valid.iter().any(|i| i.kind == BulkKind::Cloze);

        let basic = if needs_basic {
            let nt = self
                .get_notetype(req.basic_notetype_id)?
                .or_not_found(req.basic_notetype_id)?;
            require!(
                nt.fields.len() >= 2 && !nt.is_cloze(),
                "basic note type needs at least two fields and must not be cloze"
            );
            Some(nt)
        } else {
            None
        };
        let cloze = if needs_cloze {
            Some(self.cloze_notetype_for_bulk(req.cloze_notetype_id)?)
        } else {
            None
        };

        let tags: Vec<String> = req.tags.split_whitespace().map(Into::into).collect();
        let mut added = 0;
        for item in valid {
            let nt = match item.kind {
                BulkKind::Cloze => cloze.as_ref(),
                _ => basic.as_ref(),
            }
            .expect("note type resolved above");
            let mut note = nt.new_note();
            note.set_field(0, item.front.clone())?;
            if nt.fields.len() > 1 {
                note.set_field(1, item.back.clone())?;
            }
            note.tags = tags.clone();
            self.add_note_inner(&mut note, req.deck_id)?;
            added += 1;
        }
        Ok(added)
    }

    fn cloze_notetype_for_bulk(&mut self, ntid: Option<NotetypeId>) -> Result<Arc<Notetype>> {
        if let Some(ntid) = ntid {
            let nt = self.get_notetype(ntid)?.or_not_found(ntid)?;
            require!(
                nt.is_cloze(),
                "selected cloze note type is not a cloze type"
            );
            return Ok(nt);
        }
        if let Some(nt) = self.get_notetype_by_name("Cloze")? {
            if nt.is_cloze() {
                return Ok(nt);
            }
        }
        self.get_all_notetypes()?
            .into_iter()
            .find(|nt| nt.is_cloze())
            .or_invalid("no cloze note type in the collection")
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn kinds_and_text(items: &[BulkItem]) -> Vec<(BulkKind, &str, &str)> {
        items
            .iter()
            .map(|i| (i.kind, i.front.as_str(), i.back.as_str()))
            .collect()
    }

    #[test]
    fn parse_splits_each_supported_separator() {
        let text = "capital of France :: Paris\nperro\tdog\ngato — cat\nsol – sun\nluna - moon";
        let items = parse_bulk_text(text, false);
        assert_eq!(
            kinds_and_text(&items),
            vec![
                (BulkKind::Basic, "capital of France", "Paris"),
                (BulkKind::Basic, "perro", "dog"),
                (BulkKind::Basic, "gato", "cat"),
                (BulkKind::Basic, "sol", "sun"),
                (BulkKind::Basic, "luna", "moon"),
            ]
        );
        assert_eq!(
            items.iter().map(|i| i.line).collect::<Vec<_>>(),
            vec![1, 2, 3, 4, 5]
        );
    }

    #[test]
    fn parse_prefers_double_colon_over_later_separators() {
        let items = parse_bulk_text("a - b :: c", false);
        assert_eq!(
            kinds_and_text(&items),
            vec![(BulkKind::Basic, "a - b", "c")]
        );
    }

    #[test]
    fn parse_skips_blank_lines_and_trims_windows_newlines() {
        let items = parse_bulk_text("\r\n  uno :: one \r\n\r\n\tdos :: two\r\n", false);
        assert_eq!(
            kinds_and_text(&items),
            vec![
                (BulkKind::Basic, "uno", "one"),
                (BulkKind::Basic, "dos", "two")
            ]
        );
        assert_eq!(items[1].line, 4);
    }

    #[test]
    fn parse_marks_lines_without_answer_invalid() {
        let items = parse_bulk_text("just a sentence\nempty answer ::\n:: no question", false);
        assert!(
            items.iter().all(|i| i.kind == BulkKind::Invalid),
            "{items:?}"
        );
        assert_eq!(items[0].front, "just a sentence");
    }

    #[test]
    fn parse_numbers_bare_clozes_after_existing_ones() {
        let items = parse_bulk_text(
            "{{Madrid}} is the capital of {{c2::Spain}} in {{Europe}}",
            false,
        );
        assert_eq!(
            kinds_and_text(&items),
            vec![(
                BulkKind::Cloze,
                "{{c3::Madrid}} is the capital of {{c2::Spain}} in {{c4::Europe}}",
                ""
            )]
        );
    }

    #[test]
    fn parse_cloze_ignores_separator_inside_braces_and_keeps_extra() {
        let items = parse_bulk_text(
            "The {{c1::mitochondria::organelle}} makes ATP :: biology",
            false,
        );
        assert_eq!(
            kinds_and_text(&items),
            vec![(
                BulkKind::Cloze,
                "The {{c1::mitochondria::organelle}} makes ATP",
                "biology"
            )]
        );
    }

    #[test]
    fn parse_unclosed_braces_are_not_cloze() {
        let items = parse_bulk_text("a {{b :: c", false);
        assert_eq!(
            kinds_and_text(&items),
            vec![(BulkKind::Basic, "a {{b", "c")]
        );
    }

    #[test]
    fn parse_qa_blocks_support_spanish_prefixes_and_multiline_answers() {
        let text = "P: ¿Qué es el ATP?\nR: La moneda energética\nde la célula\n\nQ: 2+2?\nA: 4";
        let items = parse_bulk_text(text, false);
        assert_eq!(
            kinds_and_text(&items),
            vec![
                (
                    BulkKind::Basic,
                    "¿Qué es el ATP?",
                    "La moneda energética<br>de la célula"
                ),
                (BulkKind::Basic, "2+2?", "4"),
            ]
        );
        assert_eq!(items[1].line, 5);
    }

    #[test]
    fn parse_question_without_answer_is_invalid() {
        let items = parse_bulk_text("Q: lonely question\nnext :: line", false);
        assert_eq!(
            kinds_and_text(&items),
            vec![
                (BulkKind::Invalid, "lonely question", ""),
                (BulkKind::Basic, "next", "line"),
            ]
        );
    }

    #[test]
    fn parse_heading_with_plain_bullets_becomes_one_list_card() {
        let text = "Primary colours:\n- red\n- green\n* blue\nafter :: list";
        let items = parse_bulk_text(text, false);
        assert_eq!(
            kinds_and_text(&items),
            vec![
                (
                    BulkKind::Basic,
                    "Primary colours",
                    "<ul><li>red</li><li>green</li><li>blue</li></ul>"
                ),
                (BulkKind::Basic, "after", "list"),
            ]
        );
    }

    #[test]
    fn parse_bullets_with_separators_become_separate_cards() {
        let text = "Capitals:\n1. France :: Paris\n2) Spain — Madrid";
        let items = parse_bulk_text(text, false);
        assert_eq!(
            kinds_and_text(&items),
            vec![
                (BulkKind::Basic, "France", "Paris"),
                (BulkKind::Basic, "Spain", "Madrid"),
            ]
        );
    }

    #[test]
    fn parse_escapes_html_unless_requested() {
        let escaped = parse_bulk_text("<b>x</b> & y :: z", false);
        assert_eq!(escaped[0].front, "&lt;b&gt;x&lt;/b&gt; &amp; y");
        let raw = parse_bulk_text("<b>x</b> :: z", true);
        assert_eq!(raw[0].front, "<b>x</b>");
    }

    #[test]
    fn parse_empty_input_yields_no_items() {
        assert!(parse_bulk_text("", false).is_empty());
        assert!(parse_bulk_text("\n \n\t\n", false).is_empty());
    }

    #[test]
    fn parse_handles_multibyte_text_without_panicking() {
        let items = parse_bulk_text("İstanbul :: city\nß: no\n日本 — Japan", false);
        assert_eq!(items[0].front, "İstanbul");
        assert_eq!(items[2].back, "Japan");
    }

    fn bulk_request(col: &mut Collection, text: &str) -> AddBulkNotes {
        AddBulkNotes {
            deck_id: DeckId(1),
            basic_notetype_id: col.basic_notetype().id,
            cloze_notetype_id: None,
            items: parse_bulk_text(text, false),
            tags: "maxpro  bulk".into(),
        }
    }

    #[test]
    fn add_bulk_notes_creates_basic_and_cloze_notes_and_skips_invalid() {
        let mut col = Collection::new();
        let req = bulk_request(&mut col, "uno :: one\nnot valid\n{{dos}} is two");

        let out = col.maxpro_add_bulk_notes(req).unwrap();

        assert_eq!(out.output, 2);
        let notes = col.get_all_notes();
        assert_eq!(notes.len(), 2);
        let basic = notes.iter().find(|n| n.fields()[0] == "uno").unwrap();
        assert_eq!(basic.fields()[1], "one");
        assert_eq!(basic.tags, vec!["bulk", "maxpro"]);
        let cloze = notes.iter().find(|n| n.fields()[0].contains("c1")).unwrap();
        assert_eq!(cloze.notetype_id, col.cloze_notetype().id);
        assert_eq!(col.storage.get_all_cards().len(), 2);
    }

    #[test]
    fn add_bulk_notes_is_a_single_undo_step() {
        let mut col = Collection::new();
        let req = bulk_request(&mut col, "a :: b\nc :: d");
        col.maxpro_add_bulk_notes(req).unwrap();

        col.undo().unwrap();

        assert!(col.get_all_notes().is_empty());
    }

    #[test]
    fn add_bulk_notes_rejects_cloze_type_for_basic_items_without_adding() {
        let mut col = Collection::new();
        let mut req = bulk_request(&mut col, "a :: b");
        req.basic_notetype_id = col.cloze_notetype().id;

        let err = col.maxpro_add_bulk_notes(req).unwrap_err();

        assert!(matches!(err, AnkiError::InvalidInput { .. }), "{err:?}");
        assert!(col.get_all_notes().is_empty());
    }

    #[test]
    fn add_bulk_notes_reports_missing_deck() {
        let mut col = Collection::new();
        let mut req = bulk_request(&mut col, "a :: b");
        req.deck_id = DeckId(424242);

        let err = col.maxpro_add_bulk_notes(req).unwrap_err();

        assert!(matches!(err, AnkiError::NotFound { .. }), "{err:?}");
    }
}
