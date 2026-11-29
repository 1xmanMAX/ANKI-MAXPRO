// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

//! Smart breaks: a Pomodoro-style break reminder, and a fatigue warning when
//! accuracy in the latest answers falls well below the accuracy at the start
//! of the session. The GUI keeps the session start and last break times and
//! asks for an assessment after each answer; the answers come from the
//! review log, so undone answers are not counted.

use anki_proto::maxpro::MaxproSessionHealthResponse;

use super::settings::Settings;
use crate::prelude::*;

impl Collection {
    pub fn maxpro_session_health(
        &mut self,
        session_start: TimestampMillis,
        last_break: TimestampMillis,
        now: TimestampMillis,
    ) -> Result<MaxproSessionHealthResponse> {
        // learning, review, relearning and filtered answers; not manual or
        // rescheduling entries
        let answers = self
            .storage
            .db
            .prepare_cached(
                "select ease > 1 from revlog
                 where id >= ? and ease > 0 and type in (0, 1, 2, 3)
                 order by id",
            )?
            .query_map([session_start.0], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<bool>>>()?;
        let since = last_break.0.max(session_start.0);
        let minutes_since_break = ((now.0 - since).max(0) / 60_000) as u32;
        Ok(assess_session(
            &answers,
            minutes_since_break,
            &self.maxpro_settings(),
        ))
    }
}

fn accuracy(answers: &[bool]) -> f32 {
    if answers.is_empty() {
        0.0
    } else {
        answers.iter().filter(|&&c| c).count() as f32 * 100.0 / answers.len() as f32
    }
}

/// `answers` holds whether each answer of the session was correct, oldest
/// first.
pub(crate) fn assess_session(
    answers: &[bool],
    minutes_since_break: u32,
    settings: &Settings,
) -> MaxproSessionHealthResponse {
    let window = settings.fatigue_window.max(1) as usize;
    // compare two windows that do not overlap
    let (baseline_accuracy, recent_accuracy) = if answers.len() >= window * 2 {
        (
            accuracy(&answers[..window]),
            accuracy(&answers[answers.len() - window..]),
        )
    } else {
        (0.0, 0.0)
    };
    let fatigue_detected = settings.fatigue_warning_enabled
        && answers.len() >= window * 2
        && baseline_accuracy - recent_accuracy >= settings.fatigue_drop_percent as f32;
    MaxproSessionHealthResponse {
        answers: answers.len() as u32,
        correct: answers.iter().filter(|&&c| c).count() as u32,
        minutes_since_break,
        baseline_accuracy,
        recent_accuracy,
        break_due: settings.break_reminder_enabled
            && minutes_since_break >= settings.break_interval_minutes,
        fatigue_detected,
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn settings() -> Settings {
        Settings {
            fatigue_window: 4,
            fatigue_drop_percent: 30,
            break_interval_minutes: 25,
            ..Default::default()
        }
    }

    #[test]
    fn assess_detects_fatigue_when_recent_accuracy_drops() {
        let answers = [true, true, true, true, true, false, false, true];

        let health = assess_session(&answers, 3, &settings());

        assert_eq!(health.baseline_accuracy, 100.0);
        assert_eq!(health.recent_accuracy, 50.0);
        assert!(health.fatigue_detected);
        assert!(!health.break_due);
    }

    #[test]
    fn assess_ignores_small_drops_and_short_sessions() {
        let small_drop = [true, true, true, true, true, true, true, false];
        let short = [true, true, true, false, false, false, false];

        assert!(!assess_session(&small_drop, 0, &settings()).fatigue_detected);
        let short_health = assess_session(&short, 0, &settings());
        assert!(!short_health.fatigue_detected);
        assert_eq!(short_health.baseline_accuracy, 0.0);
        assert_eq!(short_health.answers, 7);
        assert_eq!(short_health.correct, 3);
    }

    #[test]
    fn assess_respects_disabled_features() {
        let answers = [true, true, true, true, false, false, false, false];
        let disabled = Settings {
            fatigue_warning_enabled: false,
            break_reminder_enabled: false,
            ..settings()
        };

        let health = assess_session(&answers, 90, &disabled);

        assert!(!health.fatigue_detected);
        assert!(!health.break_due);
    }

    #[test]
    fn assess_flags_break_at_the_interval_boundary() {
        assert!(!assess_session(&[], 24, &settings()).break_due);
        assert!(assess_session(&[], 25, &settings()).break_due);
    }

    #[test]
    fn session_health_counts_answers_since_start_from_revlog() {
        let mut col = Collection::new();
        // (id ms, ease, type): one before the session, a manual entry, and
        // three answers in the session
        col.storage
            .db
            .execute_batch(
                "insert into revlog values (1000, 1, -1, 3, 1, 0, 0, 0, 1);
                 insert into revlog values (5000, 1, -1, 3, 1, 0, 0, 0, 1);
                 insert into revlog values (6000, 1, -1, 1, 1, 0, 0, 0, 1);
                 insert into revlog values (7000, 1, -1, 0, 1, 0, 0, 0, 4);
                 insert into revlog values (8000, 1, -1, 4, 1, 0, 0, 0, 2);",
            )
            .unwrap();

        let health = col
            .maxpro_session_health(
                TimestampMillis(5000),
                TimestampMillis(0),
                TimestampMillis(5000 + 30 * 60_000),
            )
            .unwrap();

        assert_eq!(health.answers, 3);
        assert_eq!(health.correct, 2);
        assert_eq!(health.minutes_since_break, 30);
        assert!(health.break_due);
    }
}
