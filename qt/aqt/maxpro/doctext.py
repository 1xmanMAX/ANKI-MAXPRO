# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""Plain text from a file chosen for card generation: Markdown/text as is,
PDF with `pdftotext` when it is installed, else a small built-in extractor
for the common case of text PDFs with Flate-compressed content streams.
Scanned PDFs (images only) have no text to extract."""

from __future__ import annotations

import os
import re
import shutil
import subprocess
import zlib

TEXT_EXTENSIONS = {".md", ".markdown", ".txt", ".text"}
MAX_FILE_BYTES = 50 * 1024 * 1024


class DocTextError(Exception):
    pass


def extract_text(path: str) -> str:
    ext = os.path.splitext(path)[1].lower()
    if os.path.getsize(path) > MAX_FILE_BYTES:
        raise DocTextError("file too large")
    if ext in TEXT_EXTENSIONS:
        with open(path, encoding="utf-8", errors="replace") as f:
            return markdown_to_text(f.read())
    if ext == ".pdf":
        text = _pdftotext(path)
        if text is None:
            with open(path, "rb") as f:
                text = pdf_bytes_to_text(f.read())
        if not text.strip():
            raise DocTextError("no text found in PDF")
        return text
    raise DocTextError(f"unsupported file type {ext}")


def markdown_to_text(text: str) -> str:
    """Drop Markdown markup that would only confuse card generation."""
    text = re.sub(r"```.*?```", "", text, flags=re.S)
    text = re.sub(r"!\[[^\]]*\]\([^)]*\)", "", text)
    text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", text)
    text = re.sub(r"^\s{0,3}#{1,6}\s*", "", text, flags=re.M)
    text = re.sub(r"(\*\*|__|`)", "", text)
    return text.strip()


def _pdftotext(path: str) -> str | None:
    exe = shutil.which("pdftotext")
    if not exe:
        return None
    try:
        out = subprocess.run(
            [exe, "-layout", "-enc", "UTF-8", path, "-"],
            capture_output=True,
            timeout=60,
            check=True,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    return out.stdout.decode("utf-8", "replace")


_STREAM = re.compile(rb"<<(.*?)>>\s*stream\r?\n(.*?)\r?\nendstream", re.S)
_TEXT_OBJ = re.compile(rb"BT(.*?)ET", re.S)
_TOKEN = re.compile(rb"\((?:\\.|[^\\)])*\)|\[(.*?)\]\s*TJ|T\*|Td|TD|'|\"", re.S)
_ESCAPES = {
    b"n": b"\n",
    b"r": b"\r",
    b"t": b"\t",
    b"b": b"\b",
    b"f": b"\f",
    b"(": b"(",
    b")": b")",
    b"\\": b"\\",
}


def _unescape_pdf_string(raw: bytes) -> bytes:
    out = bytearray()
    i = 0
    while i < len(raw):
        c = raw[i : i + 1]
        if c == b"\\" and i + 1 < len(raw):
            nxt = raw[i + 1 : i + 2]
            if nxt in _ESCAPES:
                out += _ESCAPES[nxt]
                i += 2
                continue
            octal = re.match(rb"[0-7]{1,3}", raw[i + 1 : i + 4])
            if octal:
                out.append(int(octal.group(0), 8) & 0xFF)
                i += 1 + len(octal.group(0))
                continue
            i += 2
            continue
        out += c
        i += 1
    return bytes(out)


def _decode(raw: bytes) -> str:
    if raw.startswith(b"\xfe\xff"):
        return raw[2:].decode("utf-16-be", "replace")
    return raw.decode("latin-1")


def pdf_bytes_to_text(data: bytes) -> str:
    """Best-effort text of a PDF: literal strings shown by Tj/TJ operators in
    content streams. Fonts with custom encodings may come out garbled; for
    those, installing pdftotext gives better results."""
    lines: list[str] = []
    for match in _STREAM.finditer(data):
        header, body = match.group(1), match.group(2)
        if b"FlateDecode" in header:
            try:
                body = zlib.decompress(body)
            except zlib.error:
                continue
        elif b"/Filter" in header:
            continue
        for obj in _TEXT_OBJ.finditer(body):
            current: list[str] = []
            for tok in _TOKEN.finditer(obj.group(1)):
                piece = tok.group(0)
                if piece.startswith(b"("):
                    current.append(_decode(_unescape_pdf_string(piece[1:-1])))
                elif piece.startswith(b"["):
                    for s in re.finditer(rb"\((?:\\.|[^\\)])*\)", tok.group(1) or b""):
                        current.append(_decode(_unescape_pdf_string(s.group(0)[1:-1])))
                elif current:
                    lines.append("".join(current))
                    current = []
            if current:
                lines.append("".join(current))
    text = "\n".join(line.strip() for line in lines)
    return re.sub(r"\n{3,}", "\n\n", text).strip()
