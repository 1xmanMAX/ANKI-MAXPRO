// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

//! Confidence calibration: before revealing the answer the learner states
//! how likely they are to recall it. Each rating is linked to the review log
//! entry it preceded, so undone reviews drop out of the statistics
//! automatically (their revlog row no longer exists).

use std::collections::BTreeMap;

use anki_proto::maxpro::maxpro_calibration_response::Bucket;
use anki_proto::maxpro::MaxproCalibrationResponse;
use rusqlite::params;
use rusqlite::OptionalExtension;

use crate::prelude::*;
use crate::search::SortMode;

impl Collection {
    /// Attach a confidence rating to the most recent answer of `card_id`.
    /// Call it right after the answer has been recorded.
    pub fn maxpro_record_confidence(&mut self, card_id: CardId, percent: u32) -> Result<()> {
        require!(
            (1..=99).contains(&percent),
            "confidence must be between 1 and 99"
        );
        let db = self.maxpro_db()?;
        let latest: Option<(i64, u8)> = db
            .query_row(
                "select id, ease from revlog where cid = ? order by id desc limit 1",
                [card_id.0],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let (revlog_id, ease) = latest.or_invalid("card has no answer to rate")?;
        require!(
            ease > 0,
            "latest entry is a manual reschedule, not an answer"
        );
        db.execute(
            "insert or replace into maxpro.confidence (revlog_id, card_id, confidence, correct, device)
             values (?, ?, ?, ?, '')",
            params![revlog_id, card_id.0, percent, ease > 1],
        )?;
        Ok(())
    }

    /// Calibration of confidence ratings for cards matching `search`,
    /// limited to answers in the last `days` days (0 for all).
    pub fn maxpro_calibration(
        &mut self,
        search: &str,
        days: u32,
    ) -> Result<MaxproCalibrationResponse> {
        self.maxpro_db()?;
        let cutoff_millis = if days > 0 {
            let timing = self.timing_today()?;
            timing
                .next_day_at
                .adding_secs(-((days as i64 + 1) * 86_400))
                .as_millis()
                .0
        } else {
            0
        };
        let all = search.trim().is_empty();
        let guard = self.search_cards_into_table(search, SortMode::NoOrder)?;
        let mut sql = String::from(
            "select c.confidence, c.correct from maxpro.confidence c
             join revlog r on r.id = c.revlog_id
             where r.id >= ?",
        );
        if !all {
            sql.push_str(" and c.card_id in (select cid from search_cids)");
        }
        let rows = guard
            .col
            .storage
            .db
            .prepare(&sql)?
            .query_map([cutoff_millis], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<Vec<(u32, bool)>>>()?;
        Ok(summarize_calibration(&rows))
    }
}

/// Group (confidence, correct) pairs into buckets and compute summary
/// scores.
pub(crate) fn summarize_calibration(rows: &[(u32, bool)]) -> MaxproCalibrationResponse {
    let mut buckets: BTreeMap<u32, (u32, u32)> = BTreeMap::new();
    let mut squared_error = 0.0f64;
    let mut confidence_sum = 0.0f64;
    let mut correct = 0u32;
    for &(percent, was_correct) in rows {
        let entry = buckets.entry(percent).or_default();
        entry.0 += 1;
        let outcome = if was_correct {
            entry.1 += 1;
            correct += 1;
            1.0
        } else {
            0.0
        };
        let p = percent as f64 / 100.0;
        squared_error += (p - outcome).powi(2);
        confidence_sum += p;
    }
    let total = rows.len() as u32;
    let (brier_score, overconfidence) = if total == 0 {
        (0.0, 0.0)
    } else {
        let n = total as f64;
        (
            (squared_error / n) as f32,
            ((confidence_sum / n - correct as f64 / n) * 100.0) as f32,
        )
    };
    MaxproCalibrationResponse {
        buckets: buckets
            .into_iter()
            .map(|(confidence_percent, (total, correct))| Bucket {
                confidence_percent,
                total,
                correct,
            })
            .collect(),
        total,
        correct,
        brier_score,
        overconfidence,
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::card::CardQueue;

    #[test]
    fn summarize_groups_by_confidence_and_scores_overconfidence() {
        let rows = [(95, true), (95, false), (50, true), (50, true)];

        let summary = summarize_calibration(&rows);

        assert_eq!(summary.total, 4);
        assert_eq!(summary.correct, 3);
        let buckets: Vec<_> = summary
            .buckets
            .iter()
            .map(|b| (b.confidence_percent, b.total, b.correct))
            .collect();
        assert_eq!(buckets, vec![(50, 2, 2), (95, 2, 1)]);
        // mean confidence 72.5% vs 75% accuracy: slightly underconfident
        assert!((summary.overconfidence - -2.5).abs() < 1e-4);
        // ((0.05^2) + (0.95^2) + 0.5^2 + 0.5^2) / 4
        assert!((summary.brier_score - 0.35125).abs() < 1e-4);
    }

    #[test]
    fn summarize_empty_input_is_all_zero() {
        let summary = summarize_calibration(&[]);
        assert_eq!(summary.total, 0);
        assert!(summary.buckets.is_empty());
        assert_eq!(summary.brier_score, 0.0);
    }

    fn col_with_answered_card(again: bool) -> (Collection, CardId) {
        let mut col = Collection::new();
        NoteAdder::basic(&mut col).add(&mut col);
        if again {
            col.answer_again();
        } else {
            col.answer_good();
        }
        let cid = col.get_first_card().id;
        (col, cid)
    }

    #[test]
    fn record_confidence_links_rating_to_latest_answer() {
        let (mut col, cid) = col_with_answered_card(false);

        col.maxpro_record_confidence(cid, 75).unwrap();
        let summary = col.maxpro_calibration("", 0).unwrap();

        assert_eq!(summary.total, 1);
        assert_eq!(summary.correct, 1);
        assert_eq!(summary.buckets[0].confidence_percent, 75);
    }

    #[test]
    fn record_confidence_counts_again_as_incorrect() {
        let (mut col, cid) = col_with_answered_card(true);

        col.maxpro_record_confidence(cid, 95).unwrap();

        assert_eq!(col.maxpro_calibration("", 0).unwrap().correct, 0);
    }

    #[test]
    fn record_confidence_rejects_out_of_range_and_unanswered_cards() {
        let mut col = Collection::new();
        NoteAdder::basic(&mut col).add(&mut col);
        let cid = col.get_first_card().id;
        assert_eq!(col.get_first_card().queue, CardQueue::New);

        let unanswered = col.maxpro_record_confidence(cid, 50).unwrap_err();
        let out_of_range = col.maxpro_record_confidence(cid, 100).unwrap_err();

        assert!(matches!(unanswered, AnkiError::InvalidInput { .. }));
        assert!(matches!(out_of_range, AnkiError::InvalidInput { .. }));
    }

    #[test]
    fn calibration_ignores_ratings_of_undone_answers() {
        let (mut col, cid) = col_with_answered_card(false);
        col.maxpro_record_confidence(cid, 75).unwrap();

        col.undo().unwrap();

        assert_eq!(col.maxpro_calibration("", 0).unwrap().total, 0);
    }

    #[test]
    fn calibration_filters_by_search() {
        let (mut col, cid) = col_with_answered_card(false);
        col.maxpro_record_confidence(cid, 75).unwrap();

        let matching = col.maxpro_calibration("deck:Default", 0).unwrap();
        let other = col.maxpro_calibration("deck:Nonexistent", 30).unwrap();

        assert_eq!(matching.total, 1);
        assert_eq!(other.total, 0);
    }
}
