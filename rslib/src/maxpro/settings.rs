// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

//! Fork settings. They are stored as JSON under one collection config key,
//! which syncs like any other config entry and is ignored by other clients.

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
    }
}
