# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

import wave
from array import array
from pathlib import Path

import pytest

from aqt.pronunciation import wav_peaks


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
