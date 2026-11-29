// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

//! Card quality review, after Piotr Wozniak's "20 rules of formulating
//! knowledge": keep items short (minimum information principle), turn
//! enumerations into cloze deletions, avoid questions with yes/no answers,
//! avoid ambiguity and near-duplicates, and deal with leeches.
//!
//! The checks are heuristics; they only list notes for the learner to look
//! at, and never change anything by themselves.

use std::collections::HashMap;
use std::sync::LazyLock;

use anki_proto::maxpro::maxpro_quality_issue::Kind;
use anki_proto::maxpro::MaxproQualityIssue;
use anki_proto::maxpro::MaxproQualityReportResponse;
use anki_proto::scheduler::bury_or_suspend_cards_request::Mode as BuryOrSuspendMode;
use regex::Regex;

use crate::prelude::*;
use crate::search::SortMode;
use crate::text::strip_html_preserving_media_filenames;

pub(crate) const LONG_QUESTION_CHARS: usize = 300;
pub(crate) const LONG_ANSWER_CHARS: usize = 250;
pub(crate) const ENUMERATION_ITEMS: usize = 4;
pub(crate) const LEECH_LAPSES: u32 = 8;
pub(crate) const DUPLICATE_SIMILARITY: u32 = 90;
const DEFAULT_LIMIT: usize = 500;
const QUESTION_PREVIEW_CHARS: usize = 120;
pub(crate) const DEFAULT_REVIEW_TAG: &str = "maxpro::review";

/// The text of one note, as the checks see it.
#[derive(Debug, Clone, Default)]
pub(crate) struct NoteText {
    pub note_id: i64,
    pub card_id: i64,
    pub is_cloze: bool,
    /// Plain text of the first field.
    pub question: String,
    /// Plain text of the other non-empty fields.
    pub answer: String,
    /// Raw HTML of the other fields, for list detection.
    pub answer_html: String,
    pub lapses: u32,
    pub leech_tag: bool,
}

fn issue(note: &NoteText, kind: Kind, value: u32, other: i64) -> MaxproQualityIssue {
    let mut question: String = note.question.chars().take(QUESTION_PREVIEW_CHARS).collect();
    if note.question.chars().count() > QUESTION_PREVIEW_CHARS {
        question.push('…');
    }
    MaxproQualityIssue {
        kind: kind as i32,
        note_id: note.note_id,
        card_id: note.card_id,
        question,
        value,
        other_note_id: other,
    }
}

/// Lowercase alphanumeric words, for comparing texts.
pub(crate) fn normalize(text: &str) -> String {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Number of items if the answer looks like a list.
pub(crate) fn enumeration_items(answer_html: &str, answer: &str) -> usize {
    static LI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<li[\s>]").unwrap());
    static BREAK: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)<br\s*/?>|</div>|</p>|\n").unwrap());
    let li = LI.find_iter(answer_html).count();
    let lines = BREAK
        .split(answer_html)
        .filter(|l| !strip_html_preserving_media_filenames(l).trim().is_empty())
        .count();
    // short comma/semicolon separated items: "red, green, blue and yellow"
    let separated = answer
        .split([',', ';', '·', '•'])
        .flat_map(|part| {
            part.split(" and ")
                .flat_map(|p| p.split(" y "))
                .collect::<Vec<_>>()
        })
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .collect::<Vec<_>>();
    let short_items = separated.len() >= ENUMERATION_ITEMS
        && separated.iter().all(|i| i.split_whitespace().count() <= 3);
    let comma_items = if short_items { separated.len() } else { 0 };
    li.max(if lines >= ENUMERATION_ITEMS { lines } else { 0 })
        .max(comma_items)
}

pub(crate) fn is_yes_no(answer: &str) -> bool {
    matches!(
        normalize(answer).as_str(),
        "yes"
            | "no"
            | "true"
            | "false"
            | "sí"
            | "si"
            | "verdadero"
            | "falso"
            | "cierto"
            | "correcto"
            | "incorrecto"
            | "y"
            | "n"
            | "v"
            | "f"
    )
}

/// Similarity of two strings as a percentage, from their edit distance.
pub(crate) fn similarity(a: &str, b: &str) -> u32 {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let longest = a.len().max(b.len());
    if longest == 0 {
        return 100;
    }
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        cur[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            cur[j + 1] = (prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    (100 * (longest - prev[b.len()]) / longest) as u32
}

/// Run every check. Each note gets at most one issue of each kind.
pub(crate) fn check_notes(notes: &[NoteText]) -> Vec<MaxproQualityIssue> {
    let mut issues = vec![];
    for note in notes {
        let qlen = note.question.chars().count();
        if qlen > LONG_QUESTION_CHARS {
            issues.push(issue(note, Kind::LongQuestion, qlen as u32, 0));
        }
        if note.is_cloze {
            // cloze text is the question; enumerations are fine there
        } else {
            let alen = note.answer.chars().count();
            if alen > LONG_ANSWER_CHARS {
                issues.push(issue(note, Kind::LongAnswer, alen as u32, 0));
            }
            let items = enumeration_items(&note.answer_html, &note.answer);
            if items >= ENUMERATION_ITEMS {
                issues.push(issue(note, Kind::Enumeration, items as u32, 0));
            }
            if is_yes_no(&note.answer) {
                issues.push(issue(note, Kind::YesNo, 0, 0));
            }
        }
        if note.leech_tag || note.lapses >= LEECH_LAPSES {
            issues.push(issue(note, Kind::Leech, note.lapses, 0));
        }
    }
    issues.extend(compare_notes(notes));
    issues
}

/// Ambiguous questions and near-duplicates. Exact question matches are
/// grouped by hash; near matches are looked for between neighbours in
/// sorted order, which finds texts differing near the end (typos, plurals,
/// punctuation) without comparing every pair.
fn compare_notes(notes: &[NoteText]) -> Vec<MaxproQualityIssue> {
    let mut issues = vec![];
    let keyed: Vec<(String, String, &NoteText)> = notes
        .iter()
        .filter(|n| !n.question.trim().is_empty())
        .map(|n| (normalize(&n.question), normalize(&n.answer), n))
        .collect();
    let mut by_question: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, (q, _, _)) in keyed.iter().enumerate() {
        by_question.entry(q.as_str()).or_default().push(i);
    }
    let mut flagged: std::collections::HashSet<i64> = Default::default();
    for group in by_question.values().filter(|g| g.len() > 1) {
        let first = &keyed[group[0]];
        for &i in &group[1..] {
            let (_, answer, note) = &keyed[i];
            let kind = if *answer == first.1 {
                Kind::NearDuplicate
            } else if !note.is_cloze {
                Kind::Ambiguous
            } else {
                continue;
            };
            issues.push(issue(note, kind, 100, first.2.note_id));
            flagged.insert(note.note_id);
        }
    }
    let mut sorted: Vec<&(String, String, &NoteText)> = keyed.iter().collect();
    sorted.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
    for pair in sorted.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if a.0 == b.0 || flagged.contains(&b.2.note_id) {
            continue;
        }
        let text_a = format!("{} {}", a.0, a.1);
        let text_b = format!("{} {}", b.0, b.1);
        if text_a.chars().count() < 10 {
            continue;
        }
        let sim = similarity(&text_a, &text_b);
        if sim >= DUPLICATE_SIMILARITY {
            issues.push(issue(b.2, Kind::NearDuplicate, sim, a.2.note_id));
            flagged.insert(b.2.note_id);
        }
    }
    issues
}

impl Collection {
    pub fn maxpro_quality_report(
        &mut self,
        search: &str,
        limit: u32,
    ) -> Result<MaxproQualityReportResponse> {
        let limit = if limit == 0 {
            DEFAULT_LIMIT
        } else {
            limit as usize
        };
        let search = if search.trim().is_empty() {
            "deck:*"
        } else {
            search
        };
        let card_info: Vec<(i64, i64, u32)> = {
            let guard = self.search_cards_into_table(search, SortMode::NoOrder)?;
            let mut stmt = guard.col.storage.db.prepare(
                "select c.nid, min(c.id), max(c.lapses) from cards c
                 where c.id in (select cid from search_cids) group by c.nid",
            )?;
            let rows = stmt
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect::<rusqlite::Result<_>>()?;
            rows
        };
        let mut notetypes: HashMap<NotetypeId, bool> = HashMap::new();
        let mut notes = Vec::with_capacity(card_info.len());
        for (nid, cid, lapses) in card_info {
            let Some(note) = self.storage.get_note(NoteId(nid))? else {
                continue;
            };
            let is_cloze = match notetypes.get(&note.notetype_id) {
                Some(&c) => c,
                None => {
                    let c = self
                        .get_notetype(note.notetype_id)?
                        .map(|nt| nt.is_cloze())
                        .unwrap_or_default();
                    notetypes.insert(note.notetype_id, c);
                    c
                }
            };
            let fields = note.fields();
            let rest: Vec<&String> = fields.iter().skip(1).filter(|f| !f.is_empty()).collect();
            let answer_html = rest
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            notes.push(NoteText {
                note_id: nid,
                card_id: cid,
                is_cloze,
                question: plain(fields.first().map(String::as_str).unwrap_or_default()),
                answer: plain(&answer_html),
                answer_html,
                lapses,
                leech_tag: note.tags.iter().any(|t| t.eq_ignore_ascii_case("leech")),
            });
        }
        let mut issues = check_notes(&notes);
        issues.sort_by_key(|i| (i.kind, i.note_id));
        let truncated = issues.len() > limit;
        issues.truncate(limit);
        Ok(MaxproQualityReportResponse {
            issues,
            notes_checked: notes.len() as u32,
            truncated,
        })
    }

    pub fn maxpro_quality_tag(&mut self, nids: &[NoteId], tag: &str) -> Result<OpOutput<usize>> {
        let tag = tag.trim();
        self.add_tags_to_notes(
            nids,
            if tag.is_empty() {
                DEFAULT_REVIEW_TAG
            } else {
                tag
            },
        )
    }

    pub fn maxpro_quality_suspend(&mut self, nids: &[NoteId]) -> Result<OpOutput<usize>> {
        if nids.is_empty() {
            return self.bury_or_suspend_cards(&[], BuryOrSuspendMode::Suspend);
        }
        let ids: Vec<String> = nids.iter().map(|n| n.0.to_string()).collect();
        let search = format!("nid:{}", ids.join(","));
        let cids = self.search_cards(search.as_str(), SortMode::NoOrder)?;
        self.bury_or_suspend_cards(&cids, BuryOrSuspendMode::Suspend)
    }
}

fn plain(html: &str) -> String {
    let text = strip_html_preserving_media_filenames(html);
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod test {
    use super::*;

    fn note(id: i64, question: &str, answer: &str) -> NoteText {
        NoteText {
            note_id: id,
            card_id: id * 10,
            question: question.into(),
            answer: plain(answer),
            answer_html: answer.into(),
            ..Default::default()
        }
    }

    fn kinds(issues: &[MaxproQualityIssue]) -> Vec<(i64, Kind)> {
        let mut out: Vec<_> = issues.iter().map(|i| (i.note_id, i.kind())).collect();
        out.sort_by_key(|(id, kind)| (*id, *kind as i32));
        out
    }

    #[test]
    fn normalize_ignores_case_and_punctuation() {
        assert_eq!(normalize("  ¿Qué es el ATP? "), "qué es el atp");
    }

    #[test]
    fn similarity_is_edit_distance_based() {
        assert_eq!(similarity("abc", "abc"), 100);
        assert_eq!(similarity("", ""), 100);
        assert_eq!(similarity("abcd", "abce"), 75);
        assert_eq!(similarity("kitten", "sitting"), 57);
    }

    #[test]
    fn enumerations_are_detected_in_lists_lines_and_commas() {
        assert_eq!(
            enumeration_items("<ul><li>a<li>b<li>c<li>d</ul>", "a b c d"),
            4
        );
        assert_eq!(enumeration_items("a<br>b<br>c<br>d", "a b c d"), 4);
        assert_eq!(enumeration_items("", "rojo, verde, azul y amarillo"), 4);
        assert_eq!(enumeration_items("", "one, two, three"), 0);
        // a sentence with commas is not a list
        assert_eq!(
            enumeration_items(
                "",
                "When it rains, the ground gets wet, which means that plants, \
                 given enough sun and time, will grow"
            ),
            0
        );
    }

    #[test]
    fn yes_no_answers_are_detected() {
        assert!(is_yes_no("Sí."));
        assert!(is_yes_no(" FALSE "));
        assert!(!is_yes_no("No, because it is acidic"));
    }

    #[test]
    fn check_notes_reports_each_rule() {
        let notes = vec![
            note(1, &"long question ".repeat(30), "short"),
            note(2, "q2", &"long answer ".repeat(30)),
            note(3, "Primary colours?", "red<br>green<br>blue<br>yellow"),
            note(4, "Is water wet?", "Yes"),
            note(5, "Capital of Georgia?", "Tbilisi"),
            note(6, "capital of georgia", "Atlanta"),
            note(7, "Who wrote Don Quixote?", "Miguel de Cervantes"),
            note(8, "Who wrote Don Quijote?", "Miguel de Cervantes"),
            NoteText {
                lapses: 9,
                ..note(9, "hard one", "answer")
            },
            NoteText {
                is_cloze: true,
                ..note(10, "{{c1::a}}", "a<br>b<br>c<br>d")
            },
        ];

        let issues = check_notes(&notes);

        assert_eq!(
            kinds(&issues),
            vec![
                (1, Kind::LongQuestion),
                (2, Kind::LongAnswer),
                (3, Kind::Enumeration),
                (4, Kind::YesNo),
                (6, Kind::Ambiguous),
                (7, Kind::NearDuplicate),
                (9, Kind::Leech),
            ]
        );
        let ambiguous = issues.iter().find(|i| i.note_id == 6).unwrap();
        assert_eq!(ambiguous.other_note_id, 5);
        let long = issues.iter().find(|i| i.note_id == 1).unwrap();
        assert!(long.question.ends_with('…'));
    }

    #[test]
    fn report_runs_on_a_collection_and_actions_apply() {
        let mut col = Collection::new();
        let nt = col.get_notetype_by_name("Basic").unwrap().unwrap();
        let mut a = nt.new_note();
        a.set_field(0, "Is the sky blue?").unwrap();
        a.set_field(1, "<b>Yes</b>").unwrap();
        col.add_note(&mut a, DeckId(1)).unwrap();
        let mut b = nt.new_note();
        b.set_field(0, "Fine question").unwrap();
        b.set_field(1, "fine answer").unwrap();
        col.add_note(&mut b, DeckId(1)).unwrap();

        let report = col.maxpro_quality_report("", 0).unwrap();
        assert_eq!(report.notes_checked, 2);
        assert_eq!(kinds(&report.issues), vec![(a.id.0, Kind::YesNo)]);

        col.maxpro_quality_tag(&[a.id], "").unwrap();
        col.maxpro_quality_suspend(&[a.id]).unwrap();
        let note = col.storage.get_note(a.id).unwrap().unwrap();
        assert_eq!(note.tags, vec![DEFAULT_REVIEW_TAG.to_string()]);
        let card = col
            .storage
            .get_card(CardId(report.issues[0].card_id))
            .unwrap()
            .unwrap();
        assert_eq!(card.queue, crate::card::CardQueue::Suspended);
    }

    #[test]
    fn report_honours_limit() {
        let mut col = Collection::new();
        let nt = col.get_notetype_by_name("Basic").unwrap().unwrap();
        for i in 0..3 {
            let mut n = nt.new_note();
            n.set_field(0, format!("Question number {i}?")).unwrap();
            n.set_field(1, "no").unwrap();
            col.add_note(&mut n, DeckId(1)).unwrap();
        }
        let report = col.maxpro_quality_report("", 2).unwrap();
        assert_eq!(report.issues.len(), 2);
        assert!(report.truncated);
    }
}
