// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

//! Exam mode: a target date per deck.
//!
//! As the exam approaches, the deck's desired retention (FSRS) is raised
//! progressively from its usual value to the configured maximum, so that
//! intervals shrink and more is remembered on the day; today's new card
//! limit is raised when needed to see every card before the exam. Both use
//! standard deck fields (the per-deck desired retention override and the
//! "today only" new limit), so other clients sync and honour them. When the
//! exam is over or the target is removed, the previous overrides are put
//! back.

use anki_proto::maxpro::maxpro_exam_plan::Day;
use anki_proto::maxpro::MaxproExamPlan;
use chrono::Duration;
use chrono::Local;
use chrono::NaiveDate;
use fsrs::FSRS5_DEFAULT_DECAY;

use super::settings::ExamTarget;
use super::settings::SETTINGS_KEY;
use crate::card::CardQueue;
use crate::config::BoolKey;
use crate::decks::NormalDeckDayLimit;
use crate::prelude::*;
use crate::scheduler::timing::SchedTimingToday;
use crate::search::SortMode;

/// Days before the exam when retention starts to rise.
const RAMP_START_DAYS: i32 = 45;
/// Days before the exam when retention reaches the maximum.
const RAMP_END_DAYS: i32 = 3;
/// Forecast length, in days.
const FORECAST_DAYS: i32 = 60;
/// Recall below this on exam day counts as weak.
const WEAK_RECALL: f32 = 0.8;

/// Desired retention (percent) the plan wants with `days_left` days to go.
pub(crate) fn planned_retention(base: u32, max: u32, days_left: i32) -> u32 {
    let max = max.max(base);
    if days_left >= RAMP_START_DAYS {
        return base;
    }
    if days_left <= RAMP_END_DAYS {
        return max;
    }
    let progress = (RAMP_START_DAYS - days_left) as f32 / (RAMP_START_DAYS - RAMP_END_DAYS) as f32;
    (base as f32 + (max - base) as f32 * progress).round() as u32
}

/// New cards per day needed to introduce `new_cards` before the exam,
/// keeping the last few days for review only.
pub(crate) fn new_per_day_needed(new_cards: u32, days_left: i32) -> u32 {
    if new_cards == 0 || days_left <= 0 {
        return 0;
    }
    let reserve = (days_left / 4).min(RAMP_END_DAYS);
    let study_days = (days_left - reserve).max(1) as u32;
    new_cards.div_ceil(study_days)
}

pub(crate) fn parse_exam_date(date: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d")
        .or_invalid(format!("invalid exam date: {date}"))
}

impl Collection {
    /// Today's local date by Anki's day boundary (the rollover hour).
    fn maxpro_today(&self) -> Result<NaiveDate> {
        let rollover = self.rollover_for_current_scheduler()? as i64;
        Ok((Local::now() - Duration::hours(rollover)).date_naive())
    }

    fn maxpro_days_left(&self, target: &ExamTarget) -> Result<i32> {
        let exam = parse_exam_date(&target.date)?;
        Ok((exam - self.maxpro_today()?).num_days() as i32)
    }

    pub fn maxpro_set_exam_target(&mut self, deck_id: DeckId, date: &str) -> Result<OpOutput<()>> {
        let date = date.trim().to_string();
        if !date.is_empty() {
            parse_exam_date(&date)?;
        }
        self.transact(Op::UpdateDeck, |col| {
            let mut settings = col.maxpro_settings();
            if let Some(pos) = settings
                .exam_targets
                .iter()
                .position(|t| t.deck_id == deck_id.0)
            {
                let old = settings.exam_targets.remove(pos);
                col.restore_exam_overrides(&old)?;
            }
            if !date.is_empty() {
                let deck = col.get_deck(deck_id)?.or_not_found(deck_id)?;
                let config_id = deck.config_id().or_invalid("filtered deck")?;
                let config = col.get_deck_config(config_id, true)?.unwrap_or_default();
                let base = (deck.effective_desired_retention(&config) * 100.0).round() as u32;
                let previous_overrides = col
                    .storage
                    .deck_with_children(deck_id)?
                    .iter()
                    .filter_map(|d| {
                        d.normal().ok().map(|n| {
                            (
                                d.id.0,
                                n.desired_retention
                                    .map(|r| (r * 100.0).round() as u32)
                                    .unwrap_or(0),
                            )
                        })
                    })
                    .collect();
                settings.exam_targets.push(ExamTarget {
                    deck_id: deck_id.0,
                    date,
                    base_retention_percent: base,
                    previous_overrides,
                });
            }
            col.set_config(SETTINGS_KEY, &settings)?;
            col.apply_exam_plans_inner()?;
            Ok(())
        })
    }

    /// Put back the desired retention overrides a target replaced.
    fn restore_exam_overrides(&mut self, target: &ExamTarget) -> Result<()> {
        let usn = self.usn()?;
        for (&did, &percent) in &target.previous_overrides {
            let Some(original) = self.storage.get_deck(DeckId(did))? else {
                continue;
            };
            let mut deck = original.clone();
            if let Ok(normal) = deck.normal_mut() {
                normal.desired_retention = (percent > 0).then(|| percent as f32 / 100.0);
            }
            self.update_deck_inner(&mut deck, original, usn)?;
        }
        Ok(())
    }

    pub fn maxpro_apply_exam_plans(&mut self) -> Result<OpOutput<usize>> {
        self.transact(Op::UpdateDeck, |col| col.apply_exam_plans_inner())
    }

    fn apply_exam_plans_inner(&mut self) -> Result<usize> {
        let mut settings = self.maxpro_settings();
        let max = settings.exam_max_retention_percent;
        let timing = self.timing_today()?;
        let usn = self.usn()?;
        let mut changed = 0;
        let mut kept = vec![];
        for target in std::mem::take(&mut settings.exam_targets) {
            let days_left = self.maxpro_days_left(&target)?;
            let decks = match self.storage.get_deck(DeckId(target.deck_id))? {
                Some(_) => self.storage.deck_with_children(DeckId(target.deck_id))?,
                None => vec![],
            };
            if days_left < 0 || decks.is_empty() {
                // exam over (or deck deleted): back to normal
                self.restore_exam_overrides(&target)?;
                changed += 1;
                continue;
            }
            let retention =
                planned_retention(target.base_retention_percent, max, days_left) as f32 / 100.0;
            let new_cards = self.exam_card_counts(&decks)?.1;
            let needed = new_per_day_needed(new_cards, days_left);
            for original in decks {
                let mut deck = original.clone();
                let is_exam_deck = deck.id.0 == target.deck_id;
                let config = match deck.config_id() {
                    Some(id) => self.get_deck_config(id, true)?.unwrap_or_default(),
                    None => continue,
                };
                let normal = deck.normal_mut()?;
                normal.desired_retention = Some(retention);
                if is_exam_deck && needed > config.inner.new_per_day {
                    let current =
                        crate::decks::limits::new_limit_today(normal, timing.days_elapsed);
                    if !matches!(current, Some(limit) if limit >= needed) {
                        normal.new_limit_today = Some(NormalDeckDayLimit {
                            limit: needed,
                            today: timing.days_elapsed,
                        });
                    }
                }
                if deck != original {
                    self.update_deck_inner(&mut deck, original, usn)?;
                    changed += 1;
                }
            }
            kept.push(target);
        }
        if kept.len() != self.maxpro_settings().exam_targets.len() {
            settings.exam_targets = kept;
            self.set_config(SETTINGS_KEY, &settings)?;
        }
        Ok(changed)
    }

    /// (total, new) cards in the decks, ignoring suspended and buried ones.
    fn exam_card_counts(&self, decks: &[Deck]) -> Result<(u32, u32)> {
        let ids = decks.iter().map(|d| d.id.0.to_string()).collect::<Vec<_>>();
        let sql = format!(
            "select count(*), coalesce(sum(queue = {new}), 0) from cards
             where (did in ({ids}) or odid in ({ids})) and queue >= 0",
            new = CardQueue::New as i8,
            ids = ids.join(","),
        );
        Ok(self
            .storage
            .db
            .query_row(&sql, [], |r| Ok((r.get(0)?, r.get(1)?)))?)
    }

    pub fn maxpro_exam_plans(&mut self) -> Result<Vec<MaxproExamPlan>> {
        let settings = self.maxpro_settings();
        let timing = self.timing_today()?;
        let fsrs_enabled = self.get_config_bool(BoolKey::Fsrs);
        let mut plans = vec![];
        for target in &settings.exam_targets {
            let Some(deck) = self.storage.get_deck(DeckId(target.deck_id))? else {
                continue;
            };
            let days_left = self.maxpro_days_left(target)?;
            let decks = self.storage.deck_with_children(deck.id)?;
            let config = match deck.config_id() {
                Some(id) => self.get_deck_config(id, true)?.unwrap_or_default(),
                None => continue,
            };
            let ids = decks.iter().map(|d| d.id.0.to_string()).collect::<Vec<_>>();
            let cards = {
                let guard = self.search_cards_into_table(
                    &format!("did:{}", ids.join(",")),
                    SortMode::NoOrder,
                )?;
                guard.col.storage.all_searched_cards()?
            };
            let summary = summarize_cards(&cards, &timing, days_left.max(0));
            let needed = new_per_day_needed(summary.new_cards, days_left);
            let planned_new = needed.max(config.inner.new_per_day);
            let mut remaining_new = summary.new_cards;
            let forecast = (0..days_left.clamp(0, FORECAST_DAYS) as usize + 1)
                .map(|day| {
                    let new_cards = planned_new.min(remaining_new);
                    remaining_new -= new_cards;
                    Day {
                        day: day as u32,
                        reviews: summary.due_by_day.get(day).copied().unwrap_or_default(),
                        new_cards,
                    }
                })
                .collect();
            plans.push(MaxproExamPlan {
                deck_id: deck.id.0,
                deck_name: deck.human_name(),
                date: target.date.clone(),
                days_left,
                base_retention_percent: target.base_retention_percent,
                planned_retention_percent: planned_retention(
                    target.base_retention_percent,
                    settings.exam_max_retention_percent,
                    days_left,
                ),
                total_cards: summary.total,
                new_cards: summary.new_cards,
                new_per_day_needed: needed,
                preset_new_per_day: config.inner.new_per_day,
                predicted_recall_percent: summary.predicted_recall * 100.0,
                weak_cards: summary.weak,
                forecast,
                fsrs_enabled,
            });
        }
        Ok(plans)
    }
}

#[derive(Debug, Default, PartialEq)]
pub(crate) struct CardSummary {
    total: u32,
    new_cards: u32,
    weak: u32,
    predicted_recall: f32,
    /// Scheduled reviews per day from today, up to the forecast length.
    due_by_day: Vec<u32>,
}

pub(crate) fn summarize_cards(
    cards: &[Card],
    timing: &SchedTimingToday,
    days_left: i32,
) -> CardSummary {
    let mut summary = CardSummary {
        due_by_day: vec![0; FORECAST_DAYS as usize + 1],
        ..Default::default()
    };
    let mut recall_sum = 0.0;
    let mut with_memory = 0u32;
    for card in cards {
        if matches!(
            card.queue,
            CardQueue::Suspended | CardQueue::SchedBuried | CardQueue::UserBuried
        ) {
            continue;
        }
        summary.total += 1;
        match card.queue {
            CardQueue::New => {
                summary.new_cards += 1;
                continue;
            }
            CardQueue::Learn | CardQueue::PreviewRepeat => summary.due_by_day[0] += 1,
            CardQueue::Review | CardQueue::DayLearn => {
                let offset = card.original_or_current_due() as i64 - timing.days_elapsed as i64;
                if let Some(slot) = summary.due_by_day.get_mut(offset.max(0) as usize) {
                    *slot += 1;
                }
            }
            _ => {}
        }
        if let Some(state) = card.memory_state {
            let elapsed_days = card.seconds_since_last_review(timing).unwrap_or_default() as f32
                / 86_400.0
                + days_left as f32;
            let recall = fsrs::current_retrievability(
                state.into(),
                elapsed_days,
                card.decay.unwrap_or(FSRS5_DEFAULT_DECAY),
            );
            recall_sum += recall;
            with_memory += 1;
            if recall < WEAK_RECALL {
                summary.weak += 1;
            }
        }
    }
    if with_memory > 0 {
        summary.predicted_recall = recall_sum / with_memory as f32;
    }
    summary
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::card::FsrsMemoryState;

    #[test]
    fn retention_ramps_up_towards_the_exam() {
        assert_eq!(planned_retention(90, 95, 100), 90);
        assert_eq!(planned_retention(90, 95, 45), 90);
        assert_eq!(planned_retention(90, 95, 24), 93);
        assert_eq!(planned_retention(90, 95, 3), 95);
        assert_eq!(planned_retention(90, 95, 0), 95);
        // never lowers a base that is already above the maximum
        assert_eq!(planned_retention(97, 95, 0), 97);
    }

    #[test]
    fn new_cards_are_spread_over_the_days_left_with_a_review_reserve() {
        assert_eq!(new_per_day_needed(0, 10), 0);
        assert_eq!(new_per_day_needed(100, 0), 0);
        // 40 days: 3 reserved, 37 study days
        assert_eq!(new_per_day_needed(370, 40), 10);
        // 4 days: 1 reserved
        assert_eq!(new_per_day_needed(7, 4), 3);
        assert_eq!(new_per_day_needed(5, 1), 5);
    }

    #[test]
    fn exam_dates_are_validated() {
        assert!(parse_exam_date("2027-02-30").is_err());
        assert!(parse_exam_date("tomorrow").is_err());
        assert!(parse_exam_date(" 2027-02-28 ").is_ok());
    }

    #[test]
    fn summary_counts_new_due_and_weak_cards() {
        let timing = SchedTimingToday {
            now: TimestampSecs(1_000_000),
            days_elapsed: 100,
            next_day_at: TimestampSecs(1_050_000),
        };
        let new = Card::default();
        let mut due_in_two = Card {
            queue: CardQueue::Review,
            ctype: crate::card::CardType::Review,
            due: 102,
            interval: 1,
            last_review_time: Some(TimestampSecs(1_000_000 - 86_400)),
            memory_state: Some(FsrsMemoryState {
                stability: 1.0,
                difficulty: 5.0,
            }),
            ..Default::default()
        };
        let suspended = Card {
            queue: CardQueue::Suspended,
            ..Default::default()
        };
        let summary = summarize_cards(&[new, due_in_two.clone(), suspended], &timing, 10);
        assert_eq!(summary.total, 2);
        assert_eq!(summary.new_cards, 1);
        assert_eq!(summary.due_by_day[2], 1);
        assert_eq!(summary.weak, 1);
        assert!(summary.predicted_recall < 0.8);

        // very stable memory stays strong
        due_in_two.memory_state = Some(FsrsMemoryState {
            stability: 1000.0,
            difficulty: 5.0,
        });
        let summary = summarize_cards(&[due_in_two], &timing, 10);
        assert_eq!(summary.weak, 0);
    }

    fn col_with_deck() -> (Collection, DeckId) {
        let mut col = Collection::new();
        for _ in 0..30 {
            NoteAdder::basic(&mut col).add(&mut col);
        }
        (col, DeckId(1))
    }

    fn date_in(col: &Collection, days: i64) -> String {
        (col.maxpro_today().unwrap() + Duration::days(days))
            .format("%Y-%m-%d")
            .to_string()
    }

    #[test]
    fn setting_a_target_adjusts_the_deck_and_removing_it_restores() {
        let (mut col, did) = col_with_deck();
        let date = date_in(&col, 2);

        col.maxpro_set_exam_target(did, &date).unwrap();

        let deck = col.storage.get_deck(did).unwrap().unwrap();
        let normal = deck.normal().unwrap();
        assert_eq!(normal.desired_retention, Some(0.95));
        // 30 new cards, 2 days left (none reserved): 15 a day > preset 20? no
        assert!(normal.new_limit_today.is_none());
        let plans = col.maxpro_exam_plans().unwrap();
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].days_left, 2);
        assert_eq!(plans[0].base_retention_percent, 90);
        assert_eq!(plans[0].new_cards, 30);
        assert_eq!(plans[0].forecast.len(), 3);
        assert_eq!(plans[0].forecast[0].new_cards, 20);

        col.maxpro_set_exam_target(did, "").unwrap();

        let deck = col.storage.get_deck(did).unwrap().unwrap();
        assert_eq!(deck.normal().unwrap().desired_retention, None);
        assert!(col.maxpro_settings().exam_targets.is_empty());
    }

    #[test]
    fn new_limit_is_raised_when_needed() {
        let (mut col, did) = col_with_deck();
        col.update_default_deck_config(|c| c.new_per_day = 5);
        let date = date_in(&col, 1);

        col.maxpro_set_exam_target(did, &date).unwrap();

        let deck = col.storage.get_deck(did).unwrap().unwrap();
        let limit = deck.normal().unwrap().new_limit_today.unwrap();
        assert_eq!(limit.limit, 30);
    }

    #[test]
    fn past_exams_are_cleared_when_applied() {
        let (mut col, did) = col_with_deck();
        col.maxpro_set_exam_target(did, &date_in(&col, 5)).unwrap();
        let mut settings = col.maxpro_settings();
        settings.exam_targets[0].date = date_in(&col, -1);
        col.set_maxpro_settings(settings).unwrap();

        col.maxpro_apply_exam_plans().unwrap();

        assert!(col.maxpro_settings().exam_targets.is_empty());
        let deck = col.storage.get_deck(did).unwrap().unwrap();
        assert_eq!(deck.normal().unwrap().desired_retention, None);
    }

    #[test]
    fn invalid_dates_are_rejected() {
        let (mut col, did) = col_with_deck();
        assert!(col.maxpro_set_exam_target(did, "31/12/2027").is_err());
        assert!(col
            .maxpro_set_exam_target(DeckId(999), "2099-01-01")
            .is_err());
    }
}
