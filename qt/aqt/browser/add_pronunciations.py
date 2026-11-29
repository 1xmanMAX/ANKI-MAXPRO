# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""Browser action: fill the audio field of the selected notes with native
pronunciations from public databases (Wiktionary, Wikimedia Commons, Lingua
Libre). See rslib/src/pronunciation."""

from __future__ import annotations

import time
from collections.abc import Callable, Sequence
from dataclasses import dataclass, field

import aqt
from anki.collection import Collection
from anki.notes import Note, NoteId
from aqt.operations import QueryOp
from aqt.operations.note import update_notes
from aqt.pronunciation import (
    PronunciationSettings,
    load_settings,
    lookup_word,
    settings_key,
    sound_filenames,
)
from aqt.qt import (
    QCheckBox,
    QComboBox,
    QDialog,
    QDialogButtonBox,
    QFormLayout,
    QLabel,
    QVBoxLayout,
    QWidget,
    qconnect,
)
from aqt.utils import disable_help_button, showInfo, tooltip, tr

# Languages offered, matching the editor's Pronunciation button.
LANGUAGES = [
    ("en", "English"),
    ("es", "Español"),
    ("fr", "Français"),
    ("de", "Deutsch"),
    ("it", "Italiano"),
    ("pt", "Português"),
    ("nl", "Nederlands"),
    ("ca", "Català"),
    ("pl", "Polski"),
    ("sv", "Svenska"),
    ("ru", "Русский"),
    ("uk", "Українська"),
    ("tr", "Türkçe"),
    ("ar", "العربية"),
    ("he", "עברית"),
    ("hi", "हिन्दी"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("zh", "中文"),
]

# Pause between lookups, to stay well within Wikimedia's rate limits.
DELAY_SECS = 0.2


@dataclass
class FillResult:
    changed: list[Note] = field(default_factory=list)
    already_had_audio: int = 0
    not_found: int = 0
    failed: int = 0
    cancelled: bool = False


def fill_notes(
    notes: Sequence[Note],
    *,
    word_field: str,
    audio_field: str,
    lang: str,
    find_recording: Callable[[str, str], str | None],
    on_progress: Callable[[int, int], None] = lambda done, total: None,
    should_cancel: Callable[[], bool] = lambda: False,
    delay: float = 0.0,
) -> FillResult:
    """Append a [sound:] tag to the audio field of each note that has none.

    `find_recording(word, lang)` returns the media filename of a downloaded
    recording, or None. Exceptions from it (eg network errors) are counted and
    don't stop the run. Notes are modified in place but not saved."""
    result = FillResult()
    total = len(notes)
    for done, note in enumerate(notes):
        if should_cancel():
            result.cancelled = True
            break
        on_progress(done, total)
        if word_field not in note or audio_field not in note:
            result.not_found += 1
            continue
        if sound_filenames(note[audio_field]):
            result.already_had_audio += 1
            continue
        word = lookup_word(note[word_field])
        if not word:
            result.not_found += 1
            continue
        try:
            filename = find_recording(word, lang)
        except Exception:
            result.failed += 1
            continue
        if not filename:
            result.not_found += 1
            continue
        note[audio_field] += f"[sound:{filename}]"
        result.changed.append(note)
        if delay and done + 1 < total:
            time.sleep(delay)
    return result


def _find_recording(col: Collection, word: str, lang: str) -> str | None:
    resp = col._backend.fetch_pronunciations(
        word=word, lang=lang, max_results=1, add_to_media=True, prefer_mp3=True
    )
    return next((a.filename for a in resp.audio if a.filename), None)


class AddPronunciationsDialog(QDialog):
    def __init__(
        self,
        parent: QWidget,
        field_names: list[str],
        settings: PronunciationSettings | None,
        note_count: int,
    ) -> None:
        super().__init__(parent)
        self.setWindowTitle(tr.browsing_add_pronunciations())
        disable_help_button(self)
        layout = QVBoxLayout(self)
        intro = QLabel(tr.browsing_add_pronunciations_intro(count=note_count))
        intro.setWordWrap(True)
        layout.addWidget(intro)

        form = QFormLayout()
        self.word_field = QComboBox()
        self.word_field.addItems(field_names)
        self.audio_field = QComboBox()
        self.audio_field.addItems(field_names)
        self.lang = QComboBox()
        for code, name in LANGUAGES:
            self.lang.addItem(name, code)
        form.addRow(tr.editing_pronunciation_word_field(), self.word_field)
        form.addRow(tr.editing_pronunciation_audio_field(), self.audio_field)
        form.addRow(tr.editing_pronunciation_language(), self.lang)
        layout.addLayout(form)

        self.auto_fill = QCheckBox(tr.editing_pronunciation_autofill())
        layout.addWidget(self.auto_fill)
        note = QLabel(tr.editing_pronunciation_credit())
        note.setWordWrap(True)
        layout.addWidget(note)

        if settings:
            self.word_field.setCurrentText(settings.word_field)
            self.audio_field.setCurrentText(settings.audio_field)
            self.lang.setCurrentIndex(max(0, self.lang.findData(settings.lang)))
            self.auto_fill.setChecked(settings.auto_fill)
        elif len(field_names) > 1:
            self.audio_field.setCurrentIndex(len(field_names) - 1)

        self.buttons = QDialogButtonBox(
            QDialogButtonBox.StandardButton.Ok | QDialogButtonBox.StandardButton.Cancel
        )
        qconnect(self.buttons.accepted, self.accept)
        qconnect(self.buttons.rejected, self.reject)
        qconnect(self.word_field.currentIndexChanged, self._validate)
        qconnect(self.audio_field.currentIndexChanged, self._validate)
        layout.addWidget(self.buttons)
        self._validate()

    def _validate(self) -> None:
        ok_button = self.buttons.button(QDialogButtonBox.StandardButton.Ok)
        assert ok_button is not None
        ok_button.setEnabled(
            self.word_field.currentText() != self.audio_field.currentText()
        )

    def chosen(self) -> PronunciationSettings:
        return PronunciationSettings(
            word_field=self.word_field.currentText(),
            audio_field=self.audio_field.currentText(),
            lang=self.lang.currentData(),
            auto_fill=self.auto_fill.isChecked(),
        )


def add_pronunciations(*, parent: QWidget, note_ids: Sequence[NoteId]) -> None:
    mw = aqt.mw
    assert mw is not None
    if not note_ids:
        return
    col = mw.col
    notetype = col.get_note(note_ids[0]).note_type()
    assert notetype is not None
    field_names = [f["name"] for f in notetype["flds"]]
    dialog = AddPronunciationsDialog(
        parent, field_names, load_settings(col, notetype["id"]), len(note_ids)
    )
    if not dialog.exec():
        return
    chosen = dialog.chosen()
    # Remember the choice for this note type, for the editor and reviewer too.
    col.set_config(
        settings_key(notetype["id"]),
        {
            "wordField": chosen.word_field,
            "audioField": chosen.audio_field,
            "lang": chosen.lang,
            "autoFill": chosen.auto_fill,
        },
    )

    def report_progress(done: int, total: int) -> None:
        mw.taskman.run_on_main(
            lambda: mw.progress.update(
                label=tr.browsing_add_pronunciations_progress(
                    done=str(done), total=total
                ),
                value=done,
                max=total,
            )
        )

    def run(col: Collection) -> FillResult:
        notes = [col.get_note(nid) for nid in note_ids]
        return fill_notes(
            notes,
            word_field=chosen.word_field,
            audio_field=chosen.audio_field,
            lang=chosen.lang,
            find_recording=lambda word, lang: _find_recording(col, word, lang),
            on_progress=report_progress,
            should_cancel=mw.progress.want_cancel,
            delay=DELAY_SECS,
        )

    def on_done(result: FillResult) -> None:
        summary = tr.browsing_add_pronunciations_done(
            added=str(len(result.changed)),
            skipped=str(result.already_had_audio),
            missing=str(result.not_found + result.failed),
        )
        if result.changed:
            update_notes(parent=parent, notes=result.changed).success(
                lambda _: tooltip(summary, parent=parent)
            ).run_in_background()
        else:
            showInfo(summary, parent=parent)

    QueryOp(parent=parent, op=run, success=on_done).with_progress(
        tr.browsing_add_pronunciations()
    ).run_in_background()
