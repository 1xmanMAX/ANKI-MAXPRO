# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""Tests for the GUI-owned parts of the Anki MaxPro fork added in phase 3:
answer button suggestion, AI card generation (with a simulated provider,
never a real API), document text extraction and the main screen block."""

import json
import urllib.request
import zlib

import pytest

from anki import maxpro_pb2
from aqt.maxpro import ai, answer_hint, doctext, home

# Answer button suggestion


@pytest.mark.parametrize(
    ("confidence", "correct", "seconds", "ease", "reason"),
    [
        (25, True, 3.0, answer_hint.HARD, answer_hint.Reason.LUCKY),
        (50, None, 3.0, answer_hint.HARD, answer_hint.Reason.IF_CORRECT_LOW),
        (75, None, 3.0, answer_hint.GOOD, answer_hint.Reason.CONFIDENT),
        (95, None, 3.0, answer_hint.EASY, answer_hint.Reason.FAST_AND_SURE),
        (95, None, 20.0, answer_hint.GOOD, answer_hint.Reason.CONFIDENT),
        (95, False, 3.0, answer_hint.AGAIN, answer_hint.Reason.WRONG),
        (None, False, None, answer_hint.AGAIN, answer_hint.Reason.WRONG),
    ],
)
def test_suggest_combines_confidence_outcome_and_time(
    confidence, correct, seconds, ease, reason
) -> None:
    assert answer_hint.suggest(confidence, correct, seconds) == answer_hint.Suggestion(
        ease, reason
    )


def test_no_suggestion_without_confidence_or_outcome() -> None:
    assert answer_hint.suggest(None, None) is None
    assert answer_hint.suggest(None, True) is None


def test_typed_answer_comparison_ignores_case_markup_and_spacing() -> None:
    assert answer_hint.typed_answer_correct("<b>París</b>", "  parís ")
    assert answer_hint.typed_answer_correct("a &amp; b", "A & B")
    assert answer_hint.typed_answer_correct("Paris", "Londres") is False
    assert answer_hint.typed_answer_correct(None, "x") is None


def test_highlight_js_targets_one_button_and_escapes_hint() -> None:
    js = answer_hint.highlight_js(2, '</script>"x"')
    assert 'button[data-ease="2"]' in js
    assert json.dumps('</script>"x"') in js


# AI generation


def test_config_round_trip_hides_key_from_pages() -> None:
    profile: dict = {}
    cfg = ai.AiConfig(provider="openai", api_key="sk-secret", max_cards=500)
    ai.save_config(profile, cfg)

    loaded = ai.load_config(profile)

    assert loaded.api_key == "sk-secret"
    public = loaded.public_dict()
    assert public["api_key"] == "" and public["has_key"] is True
    assert "sk-secret" not in json.dumps(public)
    # out-of-range values are clamped when loading
    assert ai.AiConfig.from_dict({"max_cards": 500}).max_cards == 100
    assert ai.AiConfig.from_dict({"provider": "nope"}).provider == "anthropic"
    assert ai.AiConfig.from_dict("garbage") == ai.AiConfig()


def test_mock_provider_makes_one_card_per_sentence() -> None:
    cfg = ai.AiConfig(provider=ai.PROVIDER_MOCK, max_cards=2)

    out = ai.generate_cards("Water boils at 100 degrees. Ice is cold. Hi.", cfg)

    assert out.splitlines() == [
        "Water boils at 100 … ? :: degrees",
        "Ice is … ? :: cold",
    ]


class FakeOpener:
    """Simulated provider: records the request and returns a canned body."""

    def __init__(self, body: dict) -> None:
        self.body = body
        self.request: urllib.request.Request | None = None

    def __call__(self, request: urllib.request.Request, timeout: float) -> bytes:
        self.request = request
        return json.dumps(self.body).encode()


def test_anthropic_request_and_response() -> None:
    opener = FakeOpener(
        {
            "stop_reason": "end_turn",
            "content": [
                {"type": "thinking", "thinking": ""},
                {
                    "type": "text",
                    "text": "Here are your cards:\n```\n1. Capital of France? :: Paris\n"
                    "- The {{c1::mitochondria}} makes ATP\n```",
                },
            ],
        }
    )
    cfg = ai.AiConfig(provider=ai.PROVIDER_ANTHROPIC, api_key="k", max_cards=5)

    out = ai.generate_cards("Paris is the capital of France.", cfg, opener)

    assert out == "Capital of France? :: Paris\nThe {{c1::mitochondria}} makes ATP"
    req = opener.request
    assert req is not None
    assert req.full_url == "https://api.anthropic.com/v1/messages"
    headers = {k.lower(): v for k, v in req.header_items()}
    assert headers["x-api-key"] == "k"
    assert headers["anthropic-version"] == "2023-06-01"
    body = json.loads(req.data)  # type: ignore[arg-type]
    assert body["model"] == "claude-opus-5-5"
    assert "at most 5 cards" in body["messages"][0]["content"]
    assert "Paris is the capital" in body["messages"][0]["content"]


def test_anthropic_refusal_is_an_error() -> None:
    opener = FakeOpener({"stop_reason": "refusal", "content": []})
    cfg = ai.AiConfig(provider=ai.PROVIDER_ANTHROPIC, api_key="k")

    with pytest.raises(ai.AiError):
        ai.generate_cards("text", cfg, opener)


def test_openai_compatible_server_without_key() -> None:
    opener = FakeOpener({"choices": [{"message": {"content": "q :: a"}}]})
    cfg = ai.AiConfig(
        provider=ai.PROVIDER_OPENAI, base_url="http://localhost:11434/v1/", model="m"
    )

    assert ai.generate_cards("text", cfg, opener) == "q :: a"
    req = opener.request
    assert req is not None
    assert req.full_url == "http://localhost:11434/v1/chat/completions"
    assert "authorization" not in {k.lower() for k, _ in req.header_items()}


def test_missing_key_and_empty_text_fail_before_any_request() -> None:
    opener = FakeOpener({})
    with pytest.raises(ai.AiError):
        ai.generate_cards("text", ai.AiConfig(provider="anthropic"), opener)
    with pytest.raises(ai.AiError):
        ai.generate_cards("  ", ai.AiConfig(provider="mock"), opener)
    assert opener.request is None


def test_long_sources_are_truncated_in_the_prompt() -> None:
    prompt = ai.build_prompt("x" * (ai.MAX_SOURCE_CHARS + 100), ai.AiConfig())
    assert prompt.count("x") <= ai.MAX_SOURCE_CHARS + 20


# Document text


def test_markdown_markup_is_removed(tmp_path) -> None:
    path = tmp_path / "notes.md"
    path.write_text(
        "# Title\n\nSome **bold** [link](http://x) text.\n\n```\ncode\n```\n![img](a.png)",
        encoding="utf-8",
    )

    assert doctext.extract_text(str(path)) == "Title\n\nSome bold link text."


def _tiny_pdf(content: bytes) -> bytes:
    stream = zlib.compress(content)
    return (
        b"%PDF-1.4\n1 0 obj\n<< /Length "
        + str(len(stream)).encode()
        + b" /Filter /FlateDecode >>\nstream\n"
        + stream
        + b"\nendstream\nendobj\n%%EOF"
    )


def test_builtin_pdf_extractor_reads_text_operators() -> None:
    pdf = _tiny_pdf(
        b"BT /F1 12 Tf 72 700 Td (Hello \\(PDF\\)) Tj 0 -14 Td "
        b"[(Wor) -20 (ld)] TJ ET"
    )

    assert doctext.pdf_bytes_to_text(pdf) == "Hello (PDF)\nWorld"


def test_unsupported_files_are_rejected(tmp_path) -> None:
    path = tmp_path / "a.docx"
    path.write_bytes(b"x")
    with pytest.raises(doctext.DocTextError):
        doctext.extract_text(str(path))


# Main screen block


def _status(**kw) -> maxpro_pb2.MaxproGoalStatusResponse:
    status = maxpro_pb2.MaxproGoalStatusResponse(
        enabled=True, goal=50, today=25, streak=3, grace_days_per_week=1, **kw
    )
    for ago, st in enumerate([3, 0, 1, 0]):
        status.history.add(days_ago=ago, answers=10, status=st)
    return status


def test_goal_html_shows_progress_days_and_exams() -> None:
    out = home.goal_html(
        _status(),
        today_label="Today 25/50",
        streak_label="3 <days>",
        grace_label="",
        exam_lines=["Exam: Bio in 5 days"],
    )

    assert 'style="width:50%"' in out
    assert "3 &lt;days&gt;" in out
    assert out.count('class="day ') == 4
    assert 'class="day grace"' in out
    assert "Exam: Bio in 5 days" in out


def test_goal_html_is_empty_when_disabled_and_no_exams() -> None:
    status = maxpro_pb2.MaxproGoalStatusResponse(enabled=False)
    assert (
        home.goal_html(
            status, today_label="", streak_label="", grace_label="", exam_lines=[]
        )
        == ""
    )
