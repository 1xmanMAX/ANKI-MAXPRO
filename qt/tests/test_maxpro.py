# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""Tests for the GUI-owned parts of the Anki MaxPro fork: break/fatigue
reminder state, answer-key mapping, injected HTML and branding."""

import json

import pytest

from aqt.maxpro import branding, render
from aqt.maxpro.session_logic import (
    MINUTE_MS,
    NEW_SESSION_GAP_MS,
    HealthView,
    Reminder,
    SessionTracker,
    confidence_from_key,
)


def health(answers: int = 10, break_due: bool = False, fatigue: bool = False):
    return HealthView(answers=answers, break_due=break_due, fatigue_detected=fatigue)


def test_session_tracker_starts_new_session_after_long_gap() -> None:
    tracker = SessionTracker()
    tracker.on_study_started(1_000, break_length_minutes=5)
    tracker.on_answer(2_000)

    tracker.on_study_started(2_000 + NEW_SESSION_GAP_MS, break_length_minutes=5)

    assert tracker.session_start_ms == 2_000 + NEW_SESSION_GAP_MS
    assert tracker.last_break_ms == tracker.session_start_ms


def test_session_tracker_counts_time_away_as_break_but_keeps_session() -> None:
    tracker = SessionTracker()
    tracker.on_study_started(0, break_length_minutes=5)
    tracker.on_answer(10 * MINUTE_MS)

    tracker.on_study_started(16 * MINUTE_MS, break_length_minutes=5)

    assert tracker.session_start_ms == 0
    assert tracker.last_break_ms == 16 * MINUTE_MS


def test_session_tracker_short_pause_is_not_a_break() -> None:
    tracker = SessionTracker()
    tracker.on_study_started(0, break_length_minutes=5)
    tracker.on_answer(10 * MINUTE_MS)

    tracker.on_study_started(11 * MINUTE_MS, break_length_minutes=5)

    assert tracker.last_break_ms == 0


def test_break_reminder_takes_priority_over_fatigue() -> None:
    tracker = SessionTracker()

    assert (
        tracker.reminder(health(break_due=True, fatigue=True), fatigue_window=15)
        == Reminder.BREAK
    )


def test_fatigue_warning_repeats_only_after_a_full_window() -> None:
    tracker = SessionTracker()

    first = tracker.reminder(health(answers=30, fatigue=True), fatigue_window=15)
    soon_after = tracker.reminder(health(answers=40, fatigue=True), fatigue_window=15)
    later = tracker.reminder(health(answers=45, fatigue=True), fatigue_window=15)

    assert (first, soon_after, later) == (
        Reminder.FATIGUE,
        Reminder.NONE,
        Reminder.FATIGUE,
    )


def test_taking_a_break_rearms_fatigue_warning() -> None:
    tracker = SessionTracker()
    tracker.reminder(health(answers=30, fatigue=True), fatigue_window=15)

    tracker.on_break_taken(5_000)

    assert tracker.last_break_ms == 5_000
    assert (
        tracker.reminder(health(answers=31, fatigue=True), fatigue_window=15)
        == Reminder.FATIGUE
    )


@pytest.mark.parametrize(
    ("key", "expected"), [("1", 0), ("4", 3), ("j", 1), ("5", None), ("", None)]
)
def test_confidence_from_key_follows_custom_answer_keys(
    key: str, expected: int | None
) -> None:
    answer_keys = {1: "1", 2: "j", 3: "", 4: "4"}

    assert confidence_from_key(key, answer_keys) == expected


def test_why_block_escapes_user_text_and_keeps_newlines() -> None:
    block = render.why_block_html("<script>x</script>\nline 2", "Why", "Why?")

    assert "<script>x" not in block
    assert "&lt;script&gt;x&lt;/script&gt;<br>line 2" in block
    assert "pycmd('maxpro:why')" in block


def test_why_block_without_text_shows_only_the_button() -> None:
    block = render.why_block_html("  ", "Why", "Why?")

    assert 'class="maxpro-why-text"' not in block
    assert "Why?</button>" in block


def test_confidence_bar_sends_each_level_and_escapes_labels() -> None:
    js = render.confidence_bar_js(
        "Confidence", "tip", [(25, "<b>Guess</b>"), (95, "Sure")]
    )

    # the bar markup is embedded as a JSON string literal
    markup = json.loads(js.split("d.innerHTML=")[1].split(";m.insertBefore")[0])
    assert "pycmd('maxpro:conf:25')" in markup
    assert "pycmd('maxpro:conf:95')" in markup
    assert "&lt;b&gt;Guess&lt;/b&gt;" in markup


def test_window_title_uses_central_product_name(monkeypatch) -> None:
    monkeypatch.setattr(branding, "PRODUCT_NAME", "MaxPro")

    assert branding.window_title("User 1") == "User 1 - MaxPro"
    assert branding.window_title() == "MaxPro"
