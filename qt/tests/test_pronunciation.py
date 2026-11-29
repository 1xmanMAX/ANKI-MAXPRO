# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

import wave
from array import array
from pathlib import Path

import pytest

import aqt  # noqa: F401  # initialise aqt before anki.sound, as in test_sound.py
from anki.sound import SoundOrVideoTag, TTSTag
from aqt.pronunciation import (
    PronunciationSettings,
    choose_reference,
    lookup_word,
    parse_settings,
    tts_lang_for,
    wav_peaks,
)


def _write_wav(
    path: Path, samples: list[int], rate: int = 1000, channels: int = 1
) -> None:
    with wave.open(str(path), "wb") as wav:
        wav.setnchannels(channels)
        wav.setsampwidth(2)
        wav.setframerate(rate)
        wav.writeframes(array("h", samples).tobytes())


def test_wav_peaks_reports_duration_and_bucket_count(tmp_path: Path) -> None:
    path = tmp_path / "rec.wav"
    _write_wav(path, [0] * 2500, rate=1000)

    result = wav_peaks(str(path), buckets=10)

    assert result is not None
    assert result.duration == pytest.approx(2.5)
    assert len(result.peaks) == 10


def test_wav_peaks_scales_loudest_bucket_to_one_and_keeps_silence_at_zero(
    tmp_path: Path,
) -> None:
    path = tmp_path / "rec.wav"
    # silence, then a loud negative spike, then a quieter section
    _write_wav(path, [0] * 100 + [-20000] * 100 + [5000] * 100)

    result = wav_peaks(str(path), buckets=3)

    assert result is not None
    assert result.peaks == pytest.approx([0.0, 1.0, 0.25])


def test_wav_peaks_handles_stereo_recordings(tmp_path: Path) -> None:
    path = tmp_path / "rec.wav"
    # 100 stereo frames = 200 interleaved samples
    _write_wav(path, [0, 1000] * 100, rate=100, channels=2)

    result = wav_peaks(str(path), buckets=4)

    assert result is not None
    assert result.duration == pytest.approx(1.0)
    assert result.peaks == pytest.approx([1.0] * 4)


def test_wav_peaks_never_returns_more_buckets_than_samples(tmp_path: Path) -> None:
    path = tmp_path / "rec.wav"
    _write_wav(path, [100, 200, 300])

    result = wav_peaks(str(path), buckets=160)

    assert result is not None
    assert len(result.peaks) == 3


def test_wav_peaks_returns_none_for_unreadable_or_empty_files(tmp_path: Path) -> None:
    not_wav = tmp_path / "rec.mp3"
    not_wav.write_bytes(b"ID3 not a wave file")
    empty = tmp_path / "empty.wav"
    _write_wav(empty, [])

    assert wav_peaks(str(not_wav)) is None
    assert wav_peaks(str(tmp_path / "missing.wav")) is None
    assert wav_peaks(str(empty)) is None


# Settings and choosing what to compare against
##########################################################################

SETTINGS = PronunciationSettings(
    word_field="Front", audio_field="Audio", lang="es", auto_fill=True
)


def _voices(*langs: str):
    return lambda: list(langs)


def test_parse_settings_accepts_editor_format_and_defaults_auto_fill_off() -> None:
    parsed = parse_settings({"wordField": "Front", "audioField": "Audio", "lang": "fr"})

    assert parsed == PronunciationSettings("Front", "Audio", "fr", auto_fill=False)


@pytest.mark.parametrize(
    "value",
    [
        None,
        "Front",
        {"wordField": "Front", "lang": "fr"},
        {"wordField": "Front", "audioField": "Front", "lang": "fr"},
        {"wordField": "Front", "audioField": "Audio", "lang": "French"},
    ],
)
def test_parse_settings_rejects_unusable_values(value) -> None:
    assert parse_settings(value) is None


@pytest.mark.parametrize(
    "html, expected",
    [
        ("¡Hola!", "Hola"),
        ("<b>la</b> casa [sound:x.mp3]", "la casa"),
        ("[sound:x.mp3]<br>  good   morning <div>second</div>", "good morning"),
        ("a &amp; b<style>p{}</style>", "a & b"),
        ("...", ""),
    ],
)
def test_lookup_word_takes_first_line_without_media_or_punctuation(
    html: str, expected: str
) -> None:
    assert lookup_word(html) == expected


def test_tts_lang_for_prefers_common_region_then_alphabetical() -> None:
    assert tts_lang_for("es", ["es_MX", "es_ES", "en_US"]) == "es_ES"
    assert tts_lang_for("ca", ["ca_ES", "ca_AD"]) == "ca_AD"
    assert tts_lang_for("ja", ["en_US"]) is None


def test_choose_reference_prefers_configured_audio_field_even_if_hidden() -> None:
    visible = [SoundOrVideoTag(filename="front.mp3")]
    fields = {"Front": "hola", "Audio": "[sound:Es-hola.mp3][sound:other.mp3]"}

    ref = choose_reference(
        settings=SETTINGS,
        fields=fields,
        visible_tags=visible,
        voice_langs=_voices(),
    )

    assert ref == SoundOrVideoTag(filename="Es-hola.mp3")


def test_choose_reference_falls_back_to_first_visible_recording() -> None:
    tts = TTSTag("hola", "es_ES", [], 1.0, [])
    visible = [
        tts,
        SoundOrVideoTag(filename="a.mp3"),
        SoundOrVideoTag(filename="b.mp3"),
    ]

    ref = choose_reference(
        settings=None, fields={}, visible_tags=visible, voice_langs=_voices()
    )

    assert ref == SoundOrVideoTag(filename="a.mp3")


def test_choose_reference_uses_card_tts_when_there_is_no_recording() -> None:
    tts = TTSTag("hola", "es_ES", [], 1.0, [])

    ref = choose_reference(
        settings=None, fields={}, visible_tags=[tts], voice_langs=_voices()
    )

    assert ref is tts


def test_choose_reference_reads_word_field_with_a_system_voice_as_last_resort() -> None:
    fields = {"Front": "<b>¡Hola!</b>", "Audio": ""}

    ref = choose_reference(
        settings=SETTINGS,
        fields=fields,
        visible_tags=[],
        voice_langs=_voices("en_US", "es_MX", "es_ES"),
    )

    assert ref == TTSTag(
        field_text="Hola", lang="es_ES", voices=[], speed=1.0, other_args=[]
    )


def test_choose_reference_is_none_without_audio_voice_or_settings() -> None:
    fields = {"Front": "hola", "Audio": ""}

    assert (
        choose_reference(
            settings=SETTINGS, fields=fields, visible_tags=[], voice_langs=_voices()
        )
        is None
    )
    assert (
        choose_reference(
            settings=None,
            fields=fields,
            visible_tags=[],
            voice_langs=_voices("es_ES"),
        )
        is None
    )


# Bulk "Add Pronunciations" in the browser
##########################################################################


class FakeNote(dict):
    """Enough of anki.notes.Note for fill_notes()."""


def _fill(notes, find=lambda word, lang: f"{word}.mp3", **kwargs):
    from aqt.browser.add_pronunciations import fill_notes

    return fill_notes(
        notes,
        word_field="Front",
        audio_field="Audio",
        lang="es",
        find_recording=find,
        **kwargs,
    )


def test_fill_notes_appends_recording_to_notes_without_audio() -> None:
    note = FakeNote(Front="<b>¡hola!</b>", Audio="")

    result = _fill([note])

    assert note["Audio"] == "[sound:hola.mp3]"
    assert result.changed == [note]


def test_fill_notes_leaves_notes_that_already_have_audio() -> None:
    note = FakeNote(Front="hola", Audio="[sound:mine.mp3]")
    lookups = []

    result = _fill([note], find=lambda w, l: lookups.append(w))

    assert note["Audio"] == "[sound:mine.mp3]"
    assert result.already_had_audio == 1
    assert lookups == []


def test_fill_notes_counts_missing_and_failed_lookups_without_stopping() -> None:
    def find(word: str, lang: str) -> str | None:
        if word == "offline":
            raise ConnectionError()
        return None if word == "xyzzy" else f"{word}.mp3"

    notes = [
        FakeNote(Front="offline", Audio=""),
        FakeNote(Front="xyzzy", Audio=""),
        FakeNote(Other="no fields"),
        FakeNote(Front="adiós", Audio=""),
    ]

    result = _fill(notes, find=find)

    assert result.failed == 1
    assert result.not_found == 2
    assert [n["Front"] for n in result.changed] == ["adiós"]


def test_fill_notes_stops_when_cancelled_and_reports_progress() -> None:
    notes = [FakeNote(Front=w, Audio="") for w in ("uno", "dos", "tres")]
    progress: list[tuple[int, int]] = []

    result = _fill(
        notes,
        on_progress=lambda done, total: progress.append((done, total)),
        should_cancel=lambda: len(progress) == 2,
    )

    assert result.cancelled
    assert progress == [(0, 3), (1, 3)]
    assert [n["Audio"] for n in notes] == ["[sound:uno.mp3]", "[sound:dos.mp3]", ""]
