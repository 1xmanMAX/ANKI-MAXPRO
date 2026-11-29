// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

//! Daily goal and a forgiving streak.
//!
//! A day meets the goal when it has at least the goal's number of answers
//! (counted from the review log, so it works with any client that synced
//! its reviews). Missing a day does not reset the streak if a grace day is
//! available: up to `grace_days_per_week` missed days are forgiven in any 7
//! consecutive days. Forgiven days do not add to the streak, and today never
//! breaks it while it is still in progress.

use anki_proto::maxpro::maxpro_goal_status_response::Day;
use anki_proto::maxpro::maxpro_goal_status_response::DayStatus;
use anki_proto::maxpro::MaxproGoalStatusResponse;

use crate::prelude::*;

/// Days of history shown.
const HISTORY_DAYS: usize = 14;
/// Days of review log examined for streaks.
const MAX_DAYS: u32 = 3650;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Streaks {
    pub current: u32,
    pub best: u32,
    pub grace_used: u32,
    /// Status of each day, index = days ago.
    pub statuses: Vec<DayStatus>,
}

/// Compute streaks from answer counts per day (index 0 = today). History
/// before the first studied day is ignored.
pub(crate) fn compute_streaks(counts: &[u32], goal: u32, grace_per_week: u32) -> Streaks {
    let goal = goal.max(1);
    let oldest_studied = counts.iter().rposition(|&c| c > 0);
    let mut statuses = Vec::with_capacity(counts.len());
    let mut chain = 0u32;
    let mut forgiven: Vec<usize> = vec![];
    let mut current: Option<(u32, u32)> = None;
    let mut best = 0u32;
    for (ago, &count) in counts.iter().enumerate() {
        let status = if count >= goal {
            chain += 1;
            DayStatus::Met
        } else if ago == 0 {
            DayStatus::Pending
        } else if Some(ago) > oldest_studied {
            DayStatus::Missed
        } else {
            // forgiven days within the 7 days ending (going back) at this one
            let in_window = forgiven.iter().filter(|&&f| ago - f < 7).count() as u32;
            if in_window < grace_per_week && chain > 0 {
                forgiven.push(ago);
                DayStatus::Grace
            } else {
                DayStatus::Missed
            }
        };
        if status == DayStatus::Missed {
            if current.is_none() {
                current = Some((chain, count_recent(&forgiven)));
            }
            best = best.max(chain);
            chain = 0;
            forgiven.clear();
        }
        statuses.push(status);
    }
    best = best.max(chain);
    let (current, grace_used) = current.unwrap_or((chain, count_recent(&forgiven)));
    // a grace day only makes sense between met days: trailing ones at the
    // start of the chain are shown as missed
    for status in statuses.iter_mut().rev() {
        match *status {
            DayStatus::Grace => *status = DayStatus::Missed,
            DayStatus::Met => break,
            _ => {}
        }
    }
    Streaks {
        current,
        best,
        grace_used,
        statuses,
    }
}

fn count_recent(forgiven: &[usize]) -> u32 {
    forgiven.iter().filter(|&&f| f < 7).count() as u32
}

impl Collection {
    /// Answers per day, index 0 = today, using Anki's day boundaries.
    fn answers_per_day(&mut self) -> Result<Vec<u32>> {
        let next_day_at = self.timing_today()?.next_day_at.0;
        let cutoff = (next_day_at - MAX_DAYS as i64 * 86_400) * 1000;
        let mut counts = vec![0u32; 1];
        let mut stmt = self.storage.db.prepare(
            "select (?1 - 1 - id / 1000) / 86400 as ago, count(*) from revlog
             where id >= ?2 and ease > 0 and id / 1000 < ?1 group by ago",
        )?;
        let mut rows = stmt.query([next_day_at, cutoff])?;
        while let Some(row) = rows.next()? {
            let ago: i64 = row.get(0)?;
            let n: u32 = row.get(1)?;
            let ago = ago.max(0) as usize;
            if counts.len() <= ago {
                counts.resize(ago + 1, 0);
            }
            counts[ago] += n;
        }
        Ok(counts)
    }

    pub fn maxpro_goal_status(&mut self) -> Result<MaxproGoalStatusResponse> {
        let settings = self.maxpro_settings();
        let counts = self.answers_per_day()?;
        let streaks = compute_streaks(
            &counts,
            settings.daily_goal_answers,
            settings.grace_days_per_week,
        );
        let history = (0..HISTORY_DAYS)
            .map(|ago| Day {
                days_ago: ago as u32,
                answers: counts.get(ago).copied().unwrap_or_default(),
                status: streaks
                    .statuses
                    .get(ago)
                    .copied()
                    .unwrap_or(DayStatus::Missed) as i32,
            })
            .collect();
        Ok(MaxproGoalStatusResponse {
            enabled: settings.goal_enabled,
            goal: settings.daily_goal_answers,
            today: counts[0],
            streak: streaks.current,
            best_streak: streaks.best,
            grace_days_per_week: settings.grace_days_per_week,
            grace_used: streaks.grace_used,
            history,
        })
    }
}

#[cfg(test)]
mod test {
    use DayStatus::*;

    use super::*;

    #[test]
    fn met_days_count_and_today_in_progress_does_not_break() {
        let s = compute_streaks(&[3, 10, 10, 10], 10, 0);
        assert_eq!(s.current, 3);
        assert_eq!(s.statuses, vec![Pending, Met, Met, Met]);

        let s = compute_streaks(&[12, 10, 10], 10, 0);
        assert_eq!(s.current, 3);
    }

    #[test]
    fn without_grace_a_missed_day_ends_the_streak() {
        let s = compute_streaks(&[10, 0, 10, 10, 10], 10, 0);
        assert_eq!(s.current, 1);
        assert_eq!(s.best, 3);
    }

    #[test]
    fn grace_day_bridges_a_gap_without_counting() {
        let s = compute_streaks(&[10, 2, 10, 10], 10, 1);
        assert_eq!(s.current, 3);
        assert_eq!(s.grace_used, 1);
        assert_eq!(s.statuses, vec![Met, Grace, Met, Met]);
    }

    #[test]
    fn only_n_grace_days_per_seven_days() {
        // two gaps within a week, one grace day per week
        let s = compute_streaks(&[10, 0, 10, 0, 10, 10], 10, 1);
        assert_eq!(s.current, 2);
        assert_eq!(s.best, 2);
        // gaps more than a week apart are both forgiven
        let counts = [10, 0, 10, 10, 10, 10, 10, 10, 0, 10];
        let s = compute_streaks(&counts, 10, 1);
        assert_eq!(s.current, 8);
        assert_eq!(s.grace_used, 1);
    }

    #[test]
    fn grace_is_not_used_before_the_first_studied_day() {
        let s = compute_streaks(&[0, 10, 0, 0], 10, 2);
        assert_eq!(s.current, 1);
        assert_eq!(s.statuses, vec![Pending, Met, Missed, Missed]);
    }

    #[test]
    fn empty_history_is_zero() {
        let s = compute_streaks(&[0], 10, 1);
        assert_eq!((s.current, s.best), (0, 0));
    }

    #[test]
    fn goal_status_counts_todays_answers() {
        let mut col = Collection::new();
        NoteAdder::basic(&mut col).add(&mut col);
        NoteAdder::basic(&mut col).add(&mut col);
        col.answer_good();
        col.answer_good();

        let status = col.maxpro_goal_status().unwrap();

        assert_eq!(status.today, 2);
        assert_eq!(status.goal, 50);
        assert_eq!(status.history.len(), HISTORY_DAYS);
        assert_eq!(status.history[0].status, Pending as i32);
    }
}
