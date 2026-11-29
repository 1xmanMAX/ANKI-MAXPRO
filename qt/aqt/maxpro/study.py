# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""Reviewer integration for the fork's study features: confidence ratings,
"Why?" explanations and smart breaks. Everything is wired through gui_hooks,
so reviewer.py itself is unchanged."""

from __future__ import annotations

import time
from collections.abc import Callable
from typing import TYPE_CHECKING, Any

from anki.cards import Card
from anki.errors import InvalidInput
from anki.maxpro import CONFIDENCE_LEVELS, MaxPro, Settings
from aqt import gui_hooks
from aqt.maxpro import answer_hint, render
from aqt.maxpro.session_logic import (
    HealthView,
    Reminder,
    SessionTracker,
    confidence_from_key,
)
from aqt.operations import CollectionOp
from aqt.qt import *
from aqt.reviewer import Reviewer, ReviewerBottomBar
from aqt.utils import tooltip, tr

if TYPE_CHECKING:
    from aqt.main import AnkiQt


def _now_ms() -> int:
    return int(time.time() * 1000)


def confidence_labels() -> list[tuple[int, str]]:
    names = [
        tr.maxpro_confidence_guess(),
        tr.maxpro_confidence_unsure(),
        tr.maxpro_confidence_fairly_sure(),
        tr.maxpro_confidence_sure(),
    ]
    return list(zip(CONFIDENCE_LEVELS, names))


def hint_text(suggestion: answer_hint.Suggestion) -> str:
    button = {
        answer_hint.AGAIN: tr.studying_again,
        answer_hint.HARD: tr.studying_hard,
        answer_hint.GOOD: tr.studying_good,
        answer_hint.EASY: tr.studying_easy,
    }[suggestion.ease]()
    reason = {
        answer_hint.Reason.WRONG: tr.maxpro_hint_wrong,
        answer_hint.Reason.LUCKY: tr.maxpro_hint_lucky,
        answer_hint.Reason.IF_CORRECT_LOW: tr.maxpro_hint_if_correct_low,
        answer_hint.Reason.CONFIDENT: tr.maxpro_hint_confident,
        answer_hint.Reason.FAST_AND_SURE: tr.maxpro_hint_fast_and_sure,
    }[suggestion.reason]
    return reason(button=button)


class StudyFeatures:
    def __init__(self, mw: AnkiQt) -> None:
        self.mw = mw
        self.pending_confidence: int | None = None
        self.session = SessionTracker()

    def register(self) -> None:
        gui_hooks.reviewer_did_show_question.append(self.on_show_question)
        gui_hooks.reviewer_did_show_answer.append(self.on_show_answer)
        gui_hooks.reviewer_did_answer_card.append(self.on_answer)
        gui_hooks.card_will_show.append(self.on_card_will_show)
        gui_hooks.webview_did_receive_js_message.append(self.on_js_message)
        gui_hooks.state_shortcuts_will_change.append(self.on_shortcuts)
        gui_hooks.reviewer_will_show_context_menu.append(self.on_context_menu)
        gui_hooks.state_did_change.append(self.on_state_change)

    # Helpers

    def maxpro(self) -> MaxPro | None:
        return MaxPro(self.mw.col) if self.mw.col else None

    def settings(self) -> Settings | None:
        mp = self.maxpro()
        return mp.settings() if mp else None

    def reviewer(self) -> Reviewer:
        return self.mw.reviewer

    def confidence_active(self, card: Card | None) -> bool:
        mp = self.maxpro()
        if not mp or not card:
            return False
        return mp.confidence_enabled_for_deck(card.current_deck_id())

    # Confidence

    def on_show_question(self, card: Card) -> None:
        self.pending_confidence = None
        if not self.confidence_active(card):
            return
        js = render.confidence_bar_js(
            tr.maxpro_confidence_prompt(),
            tr.maxpro_confidence_tooltip(),
            confidence_labels(),
        )
        self.reviewer().bottom.web.eval(js)

    # Answer button suggestion

    def on_show_answer(self, card: Card) -> None:
        settings = self.settings()
        if not settings or not settings.answer_suggestion_enabled:
            return
        reviewer = self.reviewer()
        correct = answer_hint.typed_answer_correct(
            reviewer.typeCorrect, getattr(reviewer, "typedAnswer", None)
        )
        try:
            seconds = card.time_taken() / 1000
        except Exception:
            seconds = None
        suggestion = answer_hint.suggest(self.pending_confidence, correct, seconds)
        if suggestion is None:
            return
        hint = hint_text(suggestion)
        reviewer.bottom.web.eval(answer_hint.highlight_js(suggestion.ease, hint))
        tooltip(hint, period=2500, parent=self.mw)

    def choose_confidence(self, percent: int) -> None:
        reviewer = self.reviewer()
        if reviewer.state != "question" or percent not in CONFIDENCE_LEVELS:
            return
        self.pending_confidence = percent
        # same path as the Show Answer button, so typed answers still work
        reviewer._getTypedAnswer()

    def on_answer(self, reviewer: Reviewer, card: Card, ease: int) -> None:
        percent, self.pending_confidence = self.pending_confidence, None
        mp = self.maxpro()
        if not mp:
            return
        if percent is not None:
            try:
                mp.record_confidence(card.id, percent)
            except InvalidInput:
                # e.g. an add-on rescheduled the card instead of answering it
                pass
        self.session.on_answer(_now_ms())
        self.check_session_health(mp)

    def on_shortcuts(self, state: str, shortcuts: list[tuple[str, Callable]]) -> None:
        if state != "review":
            return
        answer_keys = {
            ease: self.mw.pm.get_answer_key(ease) or "" for ease in (1, 2, 3, 4)
        }
        for i, (key, handler) in enumerate(shortcuts):
            index = confidence_from_key(key, answer_keys)
            if index is not None:
                shortcuts[i] = (key, self._answer_key_wrapper(index, handler))
        shortcuts.append(("w", self.on_why_shortcut))

    def _answer_key_wrapper(self, index: int, original: Callable) -> Callable:
        def handler() -> None:
            reviewer = self.reviewer()
            if reviewer.state == "question" and self.confidence_active(reviewer.card):
                self.choose_confidence(CONFIDENCE_LEVELS[index])
            else:
                original()

        return handler

    def on_context_menu(self, reviewer: Reviewer, menu: QMenu) -> None:
        mp = self.maxpro()
        card = reviewer.card
        if not mp or not card:
            return
        settings = mp.settings()
        menu.addSeparator()
        if settings.confidence_enabled:
            deck_id = card.current_deck_id()
            enabled = mp.confidence_enabled_for_deck(deck_id)
            label = (
                tr.maxpro_confidence_hide_in_deck()
                if enabled
                else tr.maxpro_confidence_show_in_deck()
            )
            action = menu.addAction(label)
            qconnect(
                action.triggered,
                lambda: self.set_confidence_for_deck(deck_id, not enabled),
            )
        if settings.why_enabled and reviewer.state == "answer":
            action = menu.addAction(tr.maxpro_why_button())
            action.setShortcut(QKeySequence("w"))
            qconnect(action.triggered, self.open_why_dialog)

    def set_confidence_for_deck(self, deck_id: int, enabled: bool) -> None:
        CollectionOp(
            parent=self.mw,
            op=lambda col: MaxPro(col).set_confidence_enabled_for_deck(
                deck_id, enabled
            ),
        ).run_in_background()

    # Why?

    def on_card_will_show(self, text: str, card: Card, kind: str) -> str:
        if kind != "reviewAnswer":
            return text
        settings = self.settings()
        mp = self.maxpro()
        if not settings or not mp or not settings.why_enabled:
            return text
        explanation = mp.explanation(card.nid)
        return text + render.why_block_html(
            explanation.text, tr.maxpro_why_heading(), tr.maxpro_why_button()
        )

    def on_why_shortcut(self) -> None:
        settings = self.settings()
        if self.reviewer().state == "answer" and settings and settings.why_enabled:
            self.open_why_dialog()

    def open_why_dialog(self) -> None:
        from aqt.maxpro.dialogs import WhyDialog

        reviewer = self.reviewer()
        card = reviewer.card
        mp = self.maxpro()
        if not card or not mp:
            return
        settings = mp.settings()
        explanation = mp.explanation(card.nid)
        dialog = WhyDialog(
            self.mw,
            explanation.text,
            stored_in_field=explanation.stored_in_field,
            field_name=settings.why_field_name,
        )
        if not dialog.exec():
            return
        text = dialog.text()
        nid = card.nid

        def after(_: Any) -> None:
            # field storage triggers a normal redraw via op changes; refresh
            # the block in place for side storage
            if (
                reviewer.card
                and reviewer.card.nid == nid
                and reviewer.state == "answer"
            ):
                reviewer.web.eval(
                    render.why_block_update_js(
                        text, tr.maxpro_why_heading(), tr.maxpro_why_button()
                    )
                )

        CollectionOp(
            parent=self.mw, op=lambda col: MaxPro(col).set_explanation(nid, text)
        ).success(after).run_in_background()

    # Messages from the reviewer web views

    def on_js_message(
        self, handled: tuple[bool, Any], message: str, context: Any
    ) -> tuple[bool, Any]:
        if not message.startswith("maxpro:"):
            return handled
        if message.startswith("maxpro:conf:") and isinstance(
            context, ReviewerBottomBar
        ):
            try:
                self.choose_confidence(int(message.split(":")[2]))
            except ValueError:
                pass
            return (True, None)
        if message == "maxpro:why" and isinstance(context, Reviewer):
            self.open_why_dialog()
            return (True, None)
        return handled

    # Smart breaks

    def on_state_change(self, new_state: str, old_state: str) -> None:
        if new_state == "review" and self.mw.col:
            settings = self.settings()
            length = settings.break_length_minutes if settings else 5
            self.session.on_study_started(_now_ms(), length)

    def check_session_health(self, mp: MaxPro) -> None:
        settings = mp.settings()
        if not (settings.break_reminder_enabled or settings.fatigue_warning_enabled):
            return
        health = mp.session_health(
            self.session.session_start_ms, self.session.last_break_ms
        )
        reminder = self.session.reminder(
            HealthView(
                answers=health.answers,
                break_due=health.break_due,
                fatigue_detected=health.fatigue_detected,
            ),
            settings.fatigue_window,
        )
        if reminder == Reminder.BREAK:
            self.show_break_reminder(health.minutes_since_break, settings)
        elif reminder == Reminder.FATIGUE:
            tooltip(
                tr.maxpro_fatigue_message(
                    baseline=str(round(health.baseline_accuracy)),
                    recent=str(round(health.recent_accuracy)),
                ),
                period=8000,
                parent=self.mw,
            )

    def show_break_reminder(self, minutes: int, settings: Settings) -> None:
        box = QMessageBox(self.mw)
        box.setIcon(QMessageBox.Icon.Information)
        box.setWindowTitle(tr.maxpro_break_title())
        box.setText(
            tr.maxpro_break_message(
                minutes=str(minutes), length=str(settings.break_length_minutes)
            )
        )
        take = box.addButton(tr.maxpro_break_take(), QMessageBox.ButtonRole.AcceptRole)
        box.addButton(tr.maxpro_break_continue(), QMessageBox.ButtonRole.RejectRole)
        box.setDefaultButton(take)
        box.exec()
        now = _now_ms()
        if box.clickedButton() is take:
            self.session.on_break_taken(now)
            self.mw.moveToState("deckBrowser")
            tooltip(
                tr.maxpro_break_started(minutes=str(settings.break_length_minutes)),
                period=6000,
                parent=self.mw,
            )
        else:
            self.session.on_break_postponed(now)


_features: StudyFeatures | None = None


def setup_study_features(mw: AnkiQt) -> StudyFeatures:
    global _features
    _features = StudyFeatures(mw)
    _features.register()
    return _features


def features() -> StudyFeatures | None:
    return _features
