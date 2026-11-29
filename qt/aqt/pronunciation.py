# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""Helpers for the reviewer's "speak and compare" pronunciation practice."""

from __future__ import annotations

import wave
from array import array
from dataclasses import dataclass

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
