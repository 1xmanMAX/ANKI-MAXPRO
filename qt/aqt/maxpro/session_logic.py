# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""GUI-side state for smart breaks, kept free of Qt so it can be unit tested.

The backend (MaxproSessionHealth) decides whether a break is due or fatigue
is visible in the answers; this class tracks the session timeline and makes
sure each reminder is shown once rather than after every answer."""

from __future__ import annotations

import enum
from dataclasses import dataclass

MINUTE_MS = 60_000

# A gap this long without answers starts a new study session.
NEW_SESSION_GAP_MS = 60 * MINUTE_MS


class Reminder(enum.Enum):
    NONE = enum.auto()
    BREAK = enum.auto()
    FATIGUE = enum.auto()


@dataclass
class HealthView:
    """The fields of MaxproSessionHealthResponse this logic uses."""

    answers: int
    break_due: bool
    fatigue_detected: bool


@dataclass
class SessionTracker:
    session_start_ms: int = 0
    last_break_ms: int = 0
    last_answer_ms: int = 0
    # answer count when the fatigue warning was last shown
    fatigue_warned_at: int | None = None
    started: bool = False

    def on_study_started(self, now_ms: int, break_length_minutes: int) -> None:
        """Called when the review screen opens."""
        idle = now_ms - self.last_answer_ms
        if not self.started or idle >= NEW_SESSION_GAP_MS:
            self.started = True
            self.session_start_ms = now_ms
            self.last_break_ms = now_ms
            self.fatigue_warned_at = None
        elif idle >= break_length_minutes * MINUTE_MS:
            # time away from the reviewer counts as a break
            self.last_break_ms = now_ms

    def on_answer(self, now_ms: int) -> None:
        self.last_answer_ms = now_ms

    def on_break_taken(self, now_ms: int) -> None:
        self.last_break_ms = now_ms
        self.fatigue_warned_at = None

    def on_break_postponed(self, now_ms: int) -> None:
        """'Keep studying' restarts the break interval."""
        self.last_break_ms = now_ms

    def reminder(self, health: HealthView, fatigue_window: int) -> Reminder:
        """Which reminder, if any, to show after the latest answer."""
        if health.break_due:
            return Reminder.BREAK
        if health.fatigue_detected and (
            self.fatigue_warned_at is None
            or health.answers - self.fatigue_warned_at >= fatigue_window
        ):
            self.fatigue_warned_at = health.answers
            return Reminder.FATIGUE
        return Reminder.NONE


def confidence_from_key(key: str, answer_keys: dict[int, str]) -> int | None:
    """Index (0-3) of the confidence level chosen with the given answer key,
    if it is one of the four answer keys."""
    if not key:
        return None
    for ease in (1, 2, 3, 4):
        if answer_keys.get(ease) == key:
            return ease - 1
    return None
