# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""Card generation with an AI provider chosen by the user.

The user's own API key is kept in the local profile (prefs21.db), never in
the collection, the side database or any synced file. The provider is asked
to answer in the quick bulk add format ("question :: answer" lines and
{{c1::cloze}} lines), and its answer is fed to the bulk add preview, where
the user checks and edits every card before anything is added.

Network access goes through an injectable `opener`, so tests use a
simulated provider and never call a real API."""

from __future__ import annotations

import json
import re
import urllib.error
import urllib.request
from collections.abc import Callable
from dataclasses import asdict, dataclass, field
from typing import Any

# Profile key holding the configuration; the profile is local to this
# computer and is not part of the collection.
PROFILE_KEY = "maxproAi"

PROVIDER_ANTHROPIC = "anthropic"
PROVIDER_OPENAI = "openai"  # also any OpenAI-compatible server (e.g. local)
PROVIDER_MOCK = "mock"
PROVIDERS = (PROVIDER_ANTHROPIC, PROVIDER_OPENAI, PROVIDER_MOCK)

DEFAULTS: dict[str, tuple[str, str]] = {
    PROVIDER_ANTHROPIC: ("https://api.anthropic.com/v1", "claude-opus-5-5"),
    PROVIDER_OPENAI: ("https://api.openai.com/v1", "gpt-4o-mini"),
    PROVIDER_MOCK: ("", "mock"),
}

# Upper bound on the text sent, to keep requests (and costs) predictable.
MAX_SOURCE_CHARS = 60_000
TIMEOUT_SECONDS = 180

Opener = Callable[[urllib.request.Request, float], bytes]


class AiError(Exception):
    pass


@dataclass
class AiConfig:
    provider: str = PROVIDER_ANTHROPIC
    base_url: str = ""
    model: str = ""
    api_key: str = field(default="", repr=False)
    max_cards: int = 20
    # Language of the cards; empty means the language of the text.
    language: str = ""

    def effective_base_url(self) -> str:
        return (self.base_url or DEFAULTS.get(self.provider, ("", ""))[0]).rstrip("/")

    def effective_model(self) -> str:
        return self.model or DEFAULTS.get(self.provider, ("", ""))[1]

    def is_ready(self) -> bool:
        if self.provider == PROVIDER_MOCK:
            return True
        if self.provider not in PROVIDERS:
            return False
        # a local OpenAI-compatible server may need no key
        return bool(self.api_key) or (
            self.provider == PROVIDER_OPENAI and bool(self.base_url)
        )

    @classmethod
    def from_dict(cls, data: Any) -> AiConfig:
        if not isinstance(data, dict):
            return cls()
        known = {f for f in cls.__dataclass_fields__}
        cfg = cls(**{k: v for k, v in data.items() if k in known})
        if cfg.provider not in PROVIDERS:
            cfg.provider = PROVIDER_ANTHROPIC
        try:
            cfg.max_cards = max(1, min(100, int(cfg.max_cards)))
        except (TypeError, ValueError):
            cfg.max_cards = 20
        return cfg

    def to_dict(self) -> dict[str, Any]:
        return asdict(self)

    def public_dict(self) -> dict[str, Any]:
        """For web pages: everything but the key."""
        data = self.to_dict()
        data["api_key"] = ""
        data["has_key"] = bool(self.api_key)
        return data


def load_config(profile: dict[str, Any] | None) -> AiConfig:
    return AiConfig.from_dict((profile or {}).get(PROFILE_KEY))


def save_config(profile: dict[str, Any], cfg: AiConfig) -> None:
    profile[PROFILE_KEY] = cfg.to_dict()


def build_prompt(text: str, cfg: AiConfig) -> str:
    language = (
        f"Write the cards in {cfg.language}."
        if cfg.language
        else "Write the cards in the language of the text."
    )
    return (
        "Create spaced-repetition flashcards from the text below. Follow the "
        "minimum information principle: one fact per card, short questions "
        "and answers, no yes/no questions, and turn lists into several cards "
        "or cloze deletions.\n"
        f"Create at most {cfg.max_cards} cards. {language}\n"
        "Answer with the cards only, one per line, no numbering and no other "
        "text, in one of these formats:\n"
        "question :: answer\n"
        "a sentence with a {{c1::hidden part}}\n\n"
        "<text>\n"
        f"{text[:MAX_SOURCE_CHARS]}\n"
        "</text>"
    )


def build_request(text: str, cfg: AiConfig) -> urllib.request.Request:
    prompt = build_prompt(text, cfg)
    base = cfg.effective_base_url()
    if cfg.provider == PROVIDER_ANTHROPIC:
        body = {
            "model": cfg.effective_model(),
            "max_tokens": 16000,
            "messages": [{"role": "user", "content": prompt}],
        }
        headers = {
            "content-type": "application/json",
            "x-api-key": cfg.api_key,
            "anthropic-version": "2023-06-01",
        }
        url = f"{base}/messages"
    elif cfg.provider == PROVIDER_OPENAI:
        body = {
            "model": cfg.effective_model(),
            "messages": [{"role": "user", "content": prompt}],
        }
        headers = {"content-type": "application/json"}
        if cfg.api_key:
            headers["authorization"] = f"Bearer {cfg.api_key}"
        url = f"{base}/chat/completions"
    else:
        raise AiError(f"provider {cfg.provider} makes no requests")
    return urllib.request.Request(
        url, data=json.dumps(body).encode("utf-8"), headers=headers, method="POST"
    )


def parse_response(provider: str, data: dict[str, Any]) -> str:
    if provider == PROVIDER_ANTHROPIC:
        if data.get("stop_reason") == "refusal":
            raise AiError("the provider declined the request")
        return "\n".join(
            block.get("text", "")
            for block in data.get("content", [])
            if isinstance(block, dict) and block.get("type") == "text"
        )
    if provider == PROVIDER_OPENAI:
        choices = data.get("choices") or []
        if not choices:
            raise AiError("empty response")
        return (choices[0].get("message") or {}).get("content") or ""
    raise AiError(f"unknown provider {provider}")


_LIST_PREFIX = re.compile(r"^\s*(?:[-*•]|\d+[.)])\s+")


def clean_cards_text(text: str) -> str:
    """Keep only lines in the bulk add formats; drop code fences,
    numbering and chatter some models add."""
    lines = []
    for line in text.splitlines():
        line = _LIST_PREFIX.sub("", line).strip()
        if not line or line.startswith("```"):
            continue
        if "::" in line or re.search(r"\{\{c\d+::", line):
            lines.append(line)
    return "\n".join(lines)


def mock_cards(text: str, cfg: AiConfig) -> str:
    """Deterministic simulated provider: one card per sentence."""
    sentences = [
        s.strip() for s in re.split(r"(?<=[.!?])\s+", text.strip()) if s.strip()
    ]
    cards = []
    for sentence in sentences[: cfg.max_cards]:
        words = sentence.rstrip(".!?").split()
        if len(words) < 3:
            continue
        cards.append(f"{' '.join(words[:-1])} … ? :: {words[-1]}")
    return "\n".join(cards)


def default_opener(request: urllib.request.Request, timeout: float) -> bytes:
    with urllib.request.urlopen(request, timeout=timeout) as resp:  # noqa: S310
        return resp.read()


def generate_cards(text: str, cfg: AiConfig, opener: Opener | None = None) -> str:
    """Bulk add text with the generated cards. Raises AiError."""
    if not text.strip():
        raise AiError("no text")
    if cfg.provider == PROVIDER_MOCK:
        return mock_cards(text, cfg)
    if not cfg.is_ready():
        raise AiError("no API key configured")
    request = build_request(text, cfg)
    try:
        raw = (opener or default_opener)(request, TIMEOUT_SECONDS)
    except urllib.error.HTTPError as err:
        detail = err.read().decode("utf-8", "replace")[:300]
        raise AiError(f"HTTP {err.code}: {detail}") from err
    except (urllib.error.URLError, OSError) as err:
        raise AiError(str(err)) from err
    try:
        data = json.loads(raw)
    except ValueError as err:
        raise AiError("invalid response") from err
    return clean_cards_text(parse_response(cfg.provider, data))
