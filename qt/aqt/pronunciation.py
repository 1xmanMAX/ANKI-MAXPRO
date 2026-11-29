# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""Helpers for pronunciation practice: the reviewer's "speak and compare",
and the per-notetype settings shared with the editor."""

from __future__ import annotations

import html as htmllib
import re
import wave
from array import array
from collections.abc import Callable, Iterable
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any

from anki.sound import AVTag, SoundOrVideoTag, TTSTag

if TYPE_CHECKING:
    from anki.collection import Collection

DEFAULT_BUCKETS = 160


@dataclass
class WavePeaks:
    # Loudest absolute sample in each bucket, scaled so the loudest bucket is 1.0.
    peaks: list[float]
    # Length of the recording in seconds.
    duration: float


def _samples(frames: bytes, sample_width: int) -> array | bytes | None:
    if sample_width == 1:
        # 8-bit WAV is unsigned; centre it on zero later.
        return frames
    if sample_width == 2:
        return array("h", frames)
    if sample_width == 4:
        return array("i", frames)
    return None


def wav_peaks(path: str, buckets: int = DEFAULT_BUCKETS) -> WavePeaks | None:
    """Summarise a PCM WAV file (as written by the voice recorder) for drawing a
    waveform. Returns None if the file can't be read as PCM WAV."""
    try:
        with wave.open(path, "rb") as wav:
            rate = wav.getframerate()
            nframes = wav.getnframes()
            width = wav.getsampwidth()
            frames = wav.readframes(nframes)
    except (OSError, EOFError, wave.Error):
        return None
    if not rate or not nframes or buckets < 1:
        return None
    samples = _samples(frames, width)
    if samples is None:
        return None

    total = len(samples)
    count = min(buckets, total)
    peaks: list[float] = []
    for i in range(count):
        chunk = samples[i * total // count : (i + 1) * total // count]
        # max()/min() run in C, which keeps long recordings fast.
        centre = 128 if width == 1 else 0
        peaks.append(float(max(max(chunk) - centre, centre - min(chunk))))

    loudest = max(peaks, default=0.0)
    if loudest > 0:
        peaks = [p / loudest for p in peaks]
    # Channels are interleaved, which doesn't matter when taking the maximum.
    return WavePeaks(peaks=peaks, duration=nframes / rate)


# Per-notetype settings (shared with the editor, see
# ts/routes/editor/pronunciation-autofill.ts)
##########################################################################

_LANG_RE = re.compile(r"^[a-z]{2,3}$")
_SOUND_RE = re.compile(r"\[sound:([^\]]+)\]")
# Edges of a field's text that aren't part of the word: punctuation, symbols, spaces.
_EDGE_RE = re.compile(r"^[\W_]+|[\W_]+$")

# Region picked for a language when several voices are installed.
_PREFERRED_REGIONS = {
    "en": "en_US",
    "es": "es_ES",
    "fr": "fr_FR",
    "de": "de_DE",
    "it": "it_IT",
    "pt": "pt_BR",
    "nl": "nl_NL",
    "zh": "zh_CN",
    "ja": "ja_JP",
    "ko": "ko_KR",
    "ru": "ru_RU",
    "ar": "ar_SA",
}


@dataclass
class PronunciationSettings:
    word_field: str
    audio_field: str
    lang: str
    auto_fill: bool


def settings_key(notetype_id: int) -> str:
    return f"maxproPronunciation_{notetype_id}"


def parse_settings(value: Any) -> PronunciationSettings | None:
    """Validate settings stored by the editor; None if missing or unusable."""
    if not isinstance(value, dict):
        return None
    word, audio, lang = (
        value.get("wordField"),
        value.get("audioField"),
        value.get("lang"),
    )
    if not (
        isinstance(word, str)
        and isinstance(audio, str)
        and isinstance(lang, str)
        and word
        and audio
        and word != audio
        and _LANG_RE.match(lang)
    ):
        return None
    return PronunciationSettings(
        word_field=word,
        audio_field=audio,
        lang=lang,
        auto_fill=value.get("autoFill") is True,
    )


def load_settings(col: Collection, notetype_id: int) -> PronunciationSettings | None:
    return parse_settings(col.get_config(settings_key(notetype_id), None))


def sound_filenames(html: str) -> list[str]:
    return _SOUND_RE.findall(html)


def lookup_word(html: str) -> str:
    """The word to look up or speak from a field: the first non-empty line,
    without HTML, media or surrounding punctuation."""
    text = _SOUND_RE.sub(" ", html)
    text = re.sub(r"(?is)<(script|style)\b.*?</\1>", "", text)
    text = re.sub(r"(?i)<br\s*/?>|</?(div|p|li)\b[^>]*>", "\n", text)
    text = htmllib.unescape(re.sub(r"<[^>]*>", "", text))
    for line in text.splitlines():
        word = " ".join(_EDGE_RE.sub("", line).split())
        if word:
            return word
    return ""


def tts_lang_for(lang: str, voice_langs: Iterable[str]) -> str | None:
    """Pick an installed TTS voice language (eg 'es_ES') for an ISO 639-1 code."""
    matching = sorted({v for v in voice_langs if v.split("_")[0].lower() == lang})
    if not matching:
        return None
    preferred = _PREFERRED_REGIONS.get(lang)
    return preferred if preferred in matching else matching[0]


def choose_reference(
    *,
    settings: PronunciationSettings | None,
    fields: dict[str, str],
    visible_tags: list[AVTag],
    voice_langs: Callable[[], Iterable[str]],
) -> AVTag | None:
    """What the user's recording is compared against, in order of preference:

    1. the recording in the note type's configured audio field (even if it's
       on the hidden side, so a word can be practised before revealing it);
    2. the first recording on the visible side;
    3. a {{tts}} tag on the visible side;
    4. a system voice (eg Microsoft voices on Windows) reading the configured
       word field.
    """
    if settings and (audio_html := fields.get(settings.audio_field)):
        if names := sound_filenames(audio_html):
            return SoundOrVideoTag(filename=names[0])
    for tag in visible_tags:
        if isinstance(tag, SoundOrVideoTag):
            return tag
    for tag in visible_tags:
        if isinstance(tag, TTSTag):
            return tag
    if settings and (word := lookup_word(fields.get(settings.word_field, ""))):
        if tts_lang := tts_lang_for(settings.lang, voice_langs()):
            return TTSTag(
                field_text=word, lang=tts_lang, voices=[], speed=1.0, other_args=[]
            )
    return None
