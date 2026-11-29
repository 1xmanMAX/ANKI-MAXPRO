// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

//! Fork settings. They are stored as JSON under one collection config key,
//! which syncs like any other config entry and is ignored by other clients.

use std::collections::HashMap;

use anki_proto::maxpro::MaxproExamTarget;
use anki_proto::maxpro::MaxproSettings;
use serde::Deserialize;
use serde::Serialize;

use crate::prelude::*;

pub(crate) const SETTINGS_KEY: &str = "maxproSettings";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub confidence_enabled: bool,
    pub confidence_disabled_deck_ids: Vec<i64>,
    pub why_enabled: bool,
    pub why_field_name: String,
    pub break_reminder_enabled: bool,
    pub break_interval_minutes: u32,
    pub break_length_minutes: u32,
    pub fatigue_warning_enabled: bool,
    pub fatigue_window: u32,
    pub fatigue_drop_percent: u32,
    pub answer_suggestion_enabled: bool,
    pub sync_enabled: bool,
    pub goal_enabled: bool,
    pub daily_goal_answers: u32,
    pub grace_days_per_week: u32,
    pub exam_targets: Vec<ExamTarget>,
    pub exam_max_retention_percent: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ExamTarget {
    pub deck_id: i64,
    pub date: String,
    pub base_retention_percent: u32,
    pub previous_overrides: HashMap<i64, u32>,
}

impl From<ExamTarget> for MaxproExamTarget {
    fn from(t: ExamTarget) -> Self {
        MaxproExamTarget {
            deck_id: t.deck_id,
            date: t.date,
            base_retention_percent: t.base_retention_percent,
            previous_overrides: t.previous_overrides,
        }
    }
}

impl From<MaxproExamTarget> for ExamTarget {
    fn from(t: MaxproExamTarget) -> Self {
        ExamTarget {
            deck_id: t.deck_id,
            date: t.date,
            base_retention_percent: t.base_retention_percent,
            previous_overrides: t.previous_overrides,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            confidence_enabled: true,
            confidence_disabled_deck_ids: vec![],
            why_enabled: true,
            why_field_name: String::new(),
            break_reminder_enabled: true,
            break_interval_minutes: 25,
            break_length_minutes: 5,
            fatigue_warning_enabled: true,
            fatigue_window: 15,
            fatigue_drop_percent: 20,
            answer_suggestion_enabled: true,
            sync_enabled: true,
            goal_enabled: true,
            daily_goal_answers: 50,
            grace_days_per_week: 1,
            exam_targets: vec![],
            exam_max_retention_percent: 95,
        }
    }
}

impl Settings {
    /// Clamp values to sane ranges, so a hand-edited or corrupt config cannot
    /// produce a reminder every few seconds or a window of zero answers.
    fn normalized(mut self) -> Self {
        self.break_interval_minutes = self.break_interval_minutes.clamp(5, 240);
        self.break_length_minutes = self.break_length_minutes.clamp(1, 60);
        self.fatigue_window = self.fatigue_window.clamp(5, 200);
        self.fatigue_drop_percent = self.fatigue_drop_percent.clamp(5, 90);
        self.why_field_name = self.why_field_name.trim().to_string();
        self.confidence_disabled_deck_ids.sort_unstable();
        self.confidence_disabled_deck_ids.dedup();
        self.daily_goal_answers = self.daily_goal_answers.clamp(1, 2000);
        self.grace_days_per_week = self.grace_days_per_week.min(3);
        self.exam_max_retention_percent = self.exam_max_retention_percent.clamp(80, 99);
        self.exam_targets
            .retain(|t| t.deck_id != 0 && !t.date.is_empty());
        self.exam_targets.sort_by_key(|t| t.deck_id);
        self.exam_targets.dedup_by_key(|t| t.deck_id);
        self
    }
}

impl From<Settings> for MaxproSettings {
    fn from(s: Settings) -> Self {
        MaxproSettings {
            confidence_enabled: s.confidence_enabled,
            confidence_disabled_deck_ids: s.confidence_disabled_deck_ids,
            why_enabled: s.why_enabled,
            why_field_name: s.why_field_name,
            break_reminder_enabled: s.break_reminder_enabled,
            break_interval_minutes: s.break_interval_minutes,
            break_length_minutes: s.break_length_minutes,
            fatigue_warning_enabled: s.fatigue_warning_enabled,
            fatigue_window: s.fatigue_window,
            fatigue_drop_percent: s.fatigue_drop_percent,
            answer_suggestion_enabled: s.answer_suggestion_enabled,
            sync_enabled: s.sync_enabled,
            goal_enabled: s.goal_enabled,
            daily_goal_answers: s.daily_goal_answers,
            grace_days_per_week: s.grace_days_per_week,
            exam_targets: s.exam_targets.into_iter().map(Into::into).collect(),
            exam_max_retention_percent: s.exam_max_retention_percent,
        }
    }
}

impl From<MaxproSettings> for Settings {
    fn from(s: MaxproSettings) -> Self {
        Settings {
            confidence_enabled: s.confidence_enabled,
            confidence_disabled_deck_ids: s.confidence_disabled_deck_ids,
            why_enabled: s.why_enabled,
            why_field_name: s.why_field_name,
            break_reminder_enabled: s.break_reminder_enabled,
            break_interval_minutes: s.break_interval_minutes,
            break_length_minutes: s.break_length_minutes,
            fatigue_warning_enabled: s.fatigue_warning_enabled,
            fatigue_window: s.fatigue_window,
            fatigue_drop_percent: s.fatigue_drop_percent,
            answer_suggestion_enabled: s.answer_suggestion_enabled,
            sync_enabled: s.sync_enabled,
            goal_enabled: s.goal_enabled,
            daily_goal_answers: s.daily_goal_answers,
            grace_days_per_week: s.grace_days_per_week,
            exam_targets: s.exam_targets.into_iter().map(Into::into).collect(),
            exam_max_retention_percent: s.exam_max_retention_percent,
        }
    }
}

impl Collection {
    pub fn maxpro_settings(&self) -> Settings {
        self.get_config_optional::<Settings, _>(SETTINGS_KEY)
            .unwrap_or_default()
            .normalized()
    }

    pub fn set_maxpro_settings(&mut self, settings: Settings) -> Result<OpOutput<()>> {
        self.set_config_json(SETTINGS_KEY, &settings.normalized(), true)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn settings_default_to_features_enabled_when_unset() {
        let col = Collection::new();

        let settings = col.maxpro_settings();

        assert!(settings.confidence_enabled);
        assert!(settings.why_enabled);
        assert_eq!(settings.break_interval_minutes, 25);
    }

    #[test]
    fn settings_round_trip_and_are_normalized() {
        let mut col = Collection::new();
        let settings = Settings {
            confidence_enabled: false,
            confidence_disabled_deck_ids: vec![5, 1, 5],
            why_field_name: "  Why ".into(),
            break_interval_minutes: 0,
            fatigue_window: 10_000,
            ..Default::default()
        };

        col.set_maxpro_settings(settings).unwrap();
        let stored = col.maxpro_settings();

        assert!(!stored.confidence_enabled);
        assert_eq!(stored.confidence_disabled_deck_ids, vec![1, 5]);
        assert_eq!(stored.why_field_name, "Why");
        assert_eq!(stored.break_interval_minutes, 5);
        assert_eq!(stored.fatigue_window, 200);
    }

    #[test]
    fn settings_missing_keys_keep_defaults() {
        let mut col = Collection::new();
        col.set_config(SETTINGS_KEY, &serde_json::json!({"why_enabled": false}))
            .unwrap();

        let stored = col.maxpro_settings();

        assert!(!stored.why_enabled);
        assert!(stored.confidence_enabled);
        assert_eq!(stored.fatigue_drop_percent, 20);
        assert!(stored.answer_suggestion_enabled);
        assert_eq!(stored.daily_goal_answers, 50);
    }

    #[test]
    fn exam_targets_round_trip_through_proto_and_drop_invalid_entries() {
        let mut col = Collection::new();
        let target = ExamTarget {
            deck_id: 1,
            date: "2027-01-15".into(),
            base_retention_percent: 90,
            previous_overrides: [(1, 0)].into_iter().collect(),
        };
        let proto: MaxproSettings = Settings {
            exam_targets: vec![target.clone(), ExamTarget::default(), target.clone()],
            grace_days_per_week: 9,
            ..Default::default()
        }
        .into();

        col.set_maxpro_settings(proto.into()).unwrap();
        let stored = col.maxpro_settings();

        assert_eq!(stored.exam_targets, vec![target]);
        assert_eq!(stored.grace_days_per_week, 3);
    }
}
