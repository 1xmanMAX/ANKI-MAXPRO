# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""Anki MaxPro fork additions: a thin, typed wrapper over the MaxproService
backend methods. Kept in its own module so upstream changes to collection.py
merge cleanly; use it as ``MaxPro(col)``."""

from __future__ import annotations

from collections.abc import Sequence
from typing import TYPE_CHECKING

from anki import maxpro_pb2
from anki.collection import OpChanges, OpChangesWithCount

if TYPE_CHECKING:
    from anki.collection import Collection

BulkItem = maxpro_pb2.MaxproBulkItem
Settings = maxpro_pb2.MaxproSettings
CalibrationResponse = maxpro_pb2.MaxproCalibrationResponse
Explanation = maxpro_pb2.MaxproExplanation
SessionHealth = maxpro_pb2.MaxproSessionHealthResponse

# Confidence levels offered before revealing the answer, as the subjective
# probability (in percent) of answering correctly.
CONFIDENCE_LEVELS: tuple[int, ...] = (25, 50, 75, 95)

# Name of the side database file, next to the collection file.
SIDE_DB_SUFFIX = ".maxpro.sqlite"


class MaxPro:
    def __init__(self, col: Collection) -> None:
        self.col = col

    # Bulk creation

    def parse_bulk_text(self, text: str, keep_html: bool = False) -> Sequence[BulkItem]:
        return self.col._backend.maxpro_parse_bulk_text(text=text, keep_html=keep_html)

    def add_bulk_notes(
        self,
        *,
        deck_id: int,
        basic_notetype_id: int,
        items: Sequence[BulkItem],
        cloze_notetype_id: int = 0,
        tags: str = "",
    ) -> OpChangesWithCount:
        return self.col._backend.maxpro_add_bulk_notes(
            deck_id=deck_id,
            basic_notetype_id=basic_notetype_id,
            cloze_notetype_id=cloze_notetype_id,
            items=items,
            tags=tags,
        )

    # Settings

    def settings(self) -> Settings:
        return self.col._backend.maxpro_get_settings()

    def set_settings(self, settings: Settings) -> OpChanges:
        return self.col._backend.maxpro_set_settings(settings)

    def confidence_enabled_for_deck(self, deck_id: int) -> bool:
        settings = self.settings()
        return (
            settings.confidence_enabled
            and deck_id not in settings.confidence_disabled_deck_ids
        )

    def set_confidence_enabled_for_deck(self, deck_id: int, enabled: bool) -> OpChanges:
        settings = self.settings()
        ids = set(settings.confidence_disabled_deck_ids)
        if enabled:
            ids.discard(deck_id)
        else:
            ids.add(deck_id)
        del settings.confidence_disabled_deck_ids[:]
        settings.confidence_disabled_deck_ids.extend(sorted(ids))
        return self.set_settings(settings)

    # Confidence calibration

    def record_confidence(self, card_id: int, percent: int) -> None:
        self.col._backend.maxpro_record_confidence(
            card_id=card_id, confidence_percent=percent
        )

    def calibration(self, search: str = "", days: int = 0) -> CalibrationResponse:
        return self.col._backend.maxpro_calibration(search=search, days=days)

    # "Why?" explanations

    def explanation(self, note_id: int) -> Explanation:
        return self.col._backend.maxpro_get_explanation(note_id)

    def set_explanation(self, note_id: int, text: str) -> OpChanges:
        return self.col._backend.maxpro_set_explanation(
            Explanation(note_id=note_id, text=text)
        )

    # Smart breaks

    def session_health(
        self, session_start_ms: int, last_break_ms: int, now_ms: int = 0
    ) -> SessionHealth:
        return self.col._backend.maxpro_session_health(
            session_start_millis=session_start_ms,
            last_break_millis=last_break_ms,
            now_millis=now_ms,
        )
