# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""Answer button suggestion from the stated confidence and the outcome.

FSRS learns from the button pressed, and its guidance is that Hard means
"recalled, but with serious difficulty". A correct answer given with low
confidence is exactly that, so the reviewer highlights Hard; a confident,
quick correct answer can be Easy; a wrong typed answer is Again. Pure
functions, so they can be tested without the reviewer."""

from __future__ import annotations

import html
import json
import re
import unicodedata
from dataclasses import dataclass
from enum import Enum

AGAIN, HARD, GOOD, EASY = 1, 2, 3, 4

# confidence (percent) at or below which a correct answer is a guess
LOW_CONFIDENCE = 50
# a confident correct answer this fast (seconds) may be Easy
EASY_MAX_SECONDS = 6.0


class Reason(Enum):
    WRONG = "wrong"
    LUCKY = "lucky"
    IF_CORRECT_LOW = "if-correct-low"
    CONFIDENT = "confident"
    FAST_AND_SURE = "fast-and-sure"


@dataclass(frozen=True)
class Suggestion:
    ease: int
    reason: Reason


def _normalize(text: str) -> str:
    text = re.sub(r"<[^>]*>", "", text)
    text = html.unescape(text)
    text = unicodedata.normalize("NFC", text)
    return " ".join(text.casefold().split())


def typed_answer_correct(expected: str | None, typed: str | None) -> bool | None:
    """Whether a typed answer matches, ignoring case, spacing and markup;
    None when the card has no typed answer."""
    if not expected:
        return None
    return _normalize(expected) == _normalize(typed or "")


def suggest(
    confidence: int | None,
    correct: bool | None,
    seconds: float | None = None,
) -> Suggestion | None:
    """Suggested button, or None when there is nothing to go on."""
    if correct is False:
        return Suggestion(AGAIN, Reason.WRONG)
    if confidence is None:
        return None
    if confidence <= LOW_CONFIDENCE:
        reason = Reason.LUCKY if correct else Reason.IF_CORRECT_LOW
        return Suggestion(HARD, reason)
    if confidence >= 90 and seconds is not None and seconds <= EASY_MAX_SECONDS:
        return Suggestion(EASY, Reason.FAST_AND_SURE)
    return Suggestion(GOOD, Reason.CONFIDENT)


def highlight_js(ease: int, hint: str) -> str:
    """JS that outlines the suggested answer button in the bottom bar and
    puts the hint in its tooltip. Nothing is inserted into the layout, so
    the bar keeps its height."""
    return (
        "(function(){"
        "document.querySelectorAll('button[data-ease]').forEach(function(b){"
        "b.style.outline='';b.style.boxShadow='';});"
        f"var b=document.querySelector('button[data-ease=\"{int(ease)}\"]');"
        "if(!b){return;}"
        "b.style.outline='3px solid #8b5cf6';b.style.outlineOffset='2px';"
        "b.style.boxShadow='0 0 8px #8b5cf6';"
        f"b.title={json.dumps(hint)};"
        "})();"
    )
