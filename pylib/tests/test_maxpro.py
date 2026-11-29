# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""Bridge tests for the Anki MaxPro fork additions. The rules themselves are
tested in Rust (rslib/src/maxpro); these check the Python wrapper's
argument mapping and the round trip through the backend."""

import os

from anki.maxpro import (
    CONFIDENCE_LEVELS,
    SIDE_DB_SUFFIX,
    SYNC_FILE_PREFIX,
    MaxPro,
    QualityIssue,
)
from tests.shared import getEmptyCol


def test_bulk_add_creates_notes_from_parsed_text() -> None:
    col = getEmptyCol()
    mp = MaxPro(col)
    items = mp.parse_bulk_text("perro :: dog\n{{gato}} is cat\nbroken line")

    out = mp.add_bulk_notes(
        deck_id=1,
        basic_notetype_id=col.models.by_name("Basic")["id"],
        items=items,
        tags="vocab",
    )

    assert out.count == 2
    assert col.note_count() == 2
    nid = col.find_notes("perro")[0]
    assert col.get_note(nid).tags == ["vocab"]


def test_confidence_for_deck_toggle_keeps_other_settings() -> None:
    col = getEmptyCol()
    mp = MaxPro(col)
    settings = mp.settings()
    settings.break_interval_minutes = 40
    mp.set_settings(settings)

    mp.set_confidence_enabled_for_deck(1, False)

    assert not mp.confidence_enabled_for_deck(1)
    assert mp.confidence_enabled_for_deck(2)
    assert mp.settings().break_interval_minutes == 40
    mp.set_confidence_enabled_for_deck(1, True)
    assert mp.confidence_enabled_for_deck(1)


def test_confidence_rating_appears_in_calibration() -> None:
    col = getEmptyCol()
    note = col.newNote()
    note["Front"] = "one"
    note["Back"] = "uno"
    col.addNote(note)
    card = col.sched.getCard()
    assert card
    col.sched.answerCard(card, 3)
    mp = MaxPro(col)

    mp.record_confidence(card.id, CONFIDENCE_LEVELS[2])

    calibration = mp.calibration("", 0)
    assert calibration.total == 1
    assert calibration.correct == 1
    assert calibration.buckets[0].confidence_percent == 75


def test_explanation_round_trip_uses_side_database_file() -> None:
    col = getEmptyCol()
    note = col.newNote()
    note["Front"] = "q"
    col.addNote(note)
    mp = MaxPro(col)

    mp.set_explanation(note.id, "because")

    assert mp.explanation(note.id).text == "because"
    assert not mp.explanation(note.id).stored_in_field
    side_db = col.path.removesuffix(".anki2") + SIDE_DB_SUFFIX
    assert os.path.exists(side_db)


def test_session_health_counts_answers_in_session() -> None:
    col = getEmptyCol()
    mp = MaxPro(col)

    health = mp.session_health(session_start_ms=0, last_break_ms=0, now_ms=60_000)

    assert health.answers == 0
    assert health.minutes_since_break == 1
    assert not health.break_due


def test_exchange_sync_data_writes_a_file_kept_by_check_media() -> None:
    col = getEmptyCol()
    mp = MaxPro(col)
    note = col.newNote()
    note["Front"] = "q"
    note["Back"] = "a"
    col.addNote(note)
    mp.set_explanation(note.id, "because")

    out = mp.exchange_sync_data(write_own=True)

    assert out.files_written == 1
    names = [n for n in os.listdir(col.media.dir()) if n.startswith(SYNC_FILE_PREFIX)]
    assert len(names) == 1
    assert names[0] not in col.media.check().unused


def test_quality_report_and_actions() -> None:
    col = getEmptyCol()
    mp = MaxPro(col)
    note = col.newNote()
    note["Front"] = "Is the sky blue?"
    note["Back"] = "yes"
    col.addNote(note)

    report = mp.quality_report()

    assert [i.kind for i in report.issues] == [QualityIssue.YES_NO]
    mp.tag_notes_for_review([note.id])
    mp.suspend_notes([note.id])
    assert col.get_note(note.id).tags == ["maxpro::review"]
    assert col.find_cards("is:suspended") == [note.cards()[0].id]


def test_exam_target_round_trip() -> None:
    import datetime

    col = getEmptyCol()
    mp = MaxPro(col)
    date = (datetime.date.today() + datetime.timedelta(days=60)).isoformat()

    mp.set_exam_target(1, date)

    plans = mp.exam_plans()
    assert len(plans) == 1
    assert plans[0].deck_id == 1
    assert plans[0].date == date
    mp.set_exam_target(1, "")
    assert not mp.exam_plans()


def test_goal_status_defaults() -> None:
    col = getEmptyCol()
    status = MaxPro(col).goal_status()
    assert status.enabled
    assert status.today == 0
    assert status.streak == 0
