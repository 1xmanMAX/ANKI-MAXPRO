# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

from __future__ import annotations

import json
from typing import TYPE_CHECKING, Any

import aqt
from anki.collection import SearchNode
from anki.decks import DeckId
from aqt.qt import *
from aqt.utils import disable_help_button, restoreGeom, saveGeom, tr
from aqt.webview import AnkiWebView, AnkiWebViewKind

if TYPE_CHECKING:
    from aqt.main import AnkiQt


class MaxproWebDialog(QDialog):
    """A window showing one of the fork's Svelte pages (ts/routes/maxpro)."""

    def __init__(
        self,
        mw: AnkiQt,
        page: str,
        title: str,
        geom_key: str,
        default_size: tuple[int, int],
    ) -> None:
        QDialog.__init__(self, mw, Qt.WindowType.Window)
        self.mw = mw
        self.geom_key = geom_key
        mw.garbage_collect_on_dialog_finish(self)
        disable_help_button(self)
        self.setWindowTitle(title)
        self.setMinimumSize(400, 300)
        self.web: AnkiWebView | None = AnkiWebView(kind=AnkiWebViewKind.MAXPRO)
        self.web.set_bridge_command(self.on_bridge_cmd, self)
        self.web.load_sveltekit_page(page)
        layout = QVBoxLayout()
        layout.setContentsMargins(0, 0, 0, 0)
        layout.addWidget(self.web)
        self.setLayout(layout)
        restoreGeom(self, geom_key, default_size=default_size)
        self.show()

    def on_bridge_cmd(self, cmd: str) -> Any:
        """Commands from the page that need Qt: opening the browser, the AI
        generator and file picker (see ai_bridge.py)."""
        if cmd.startswith("maxpro:edit:"):
            try:
                nid = int(cmd.split(":")[2])
            except ValueError:
                return None
            aqt.dialogs.open("Browser", self.mw, search=(SearchNode(nid=nid),))
            return None
        if cmd.startswith("maxpro:weakdeck:"):
            try:
                create_weak_cards_deck(self.mw, int(cmd.split(":")[2]))
            except ValueError:
                pass
            return None
        if cmd.startswith("maxpro:ai:"):
            from aqt.maxpro import ai_bridge

            return ai_bridge.handle(self, cmd[len("maxpro:ai:") :])
        return None

    def eval_js_call(self, function: str, value: Any) -> None:
        """Call window[function](value) in the page, if it defines it."""
        if self.web:
            self.web.eval(
                f"window[{json.dumps(function)}] && "
                f"window[{json.dumps(function)}]({json.dumps(value)});"
            )

    def reject(self) -> None:
        if self.web:
            self.web.cleanup()
            self.web = None
        saveGeom(self, self.geom_key)
        QDialog.reject(self)
        # pages change the collection through the backend directly, so let
        # the main window catch up (deck counts, undo menu)
        if self.mw.col:
            self.mw.reset()
            self.mw.update_undo_actions()


def weak_cards_search(col: Any, deck_name: str) -> str:
    """Cards of the deck whose recall is predicted below 80% today."""
    return col.build_search_string(
        SearchNode(deck=deck_name),
        "prop:r<0.8",
        "-is:new",
        "-is:suspended",
    )


def create_weak_cards_deck(mw: AnkiQt, deck_id: int) -> None:
    """A standard filtered deck with the deck's weakest cards first, so they
    can be studied before the exam (and synced like any filtered deck)."""
    from anki.decks import FilteredDeckConfig
    from aqt.operations.scheduling import add_or_update_filtered_deck

    deck = mw.col.decks.get(DeckId(deck_id), default=False)
    if not deck:
        return
    fd = mw.col.sched.get_or_create_filtered_deck(deck_id=0)  # type: ignore[arg-type]
    fd.name = f"{tr.maxpro_exam_weak_deck_name()} ({deck['name']})"
    existing = mw.col.decks.id_for_name(fd.name)
    if existing:
        fd = mw.col.sched.get_or_create_filtered_deck(deck_id=existing)
    term = fd.config.search_terms[0]
    term.search = weak_cards_search(mw.col, deck["name"])
    term.limit = 9999
    term.order = FilteredDeckConfig.SearchTerm.Order.RETRIEVABILITY_ASCENDING
    del fd.config.search_terms[1:]
    fd.config.reschedule = True

    def after(out: Any) -> None:
        mw.col.decks.select(out.id)
        mw.moveToState("overview")

    add_or_update_filtered_deck(parent=mw, deck=fd).success(after).run_in_background()


_open_dialogs: dict[str, MaxproWebDialog] = {}


def _open_web_dialog(
    mw: AnkiQt, page: str, title: str, default_size: tuple[int, int]
) -> None:
    existing = _open_dialogs.get(page)
    if existing is not None and existing.isVisible():
        existing.activateWindow()
        existing.raise_()
        return
    dialog = MaxproWebDialog(
        mw, page, title, f"maxpro-{page.replace('/', '-')}", default_size
    )
    _open_dialogs[page] = dialog
    qconnect(dialog.finished, lambda _: _open_dialogs.pop(page, None))


def open_bulk_add(mw: AnkiQt) -> None:
    _open_web_dialog(mw, "maxpro/bulk-add", tr.maxpro_bulk_add_title(), (900, 800))


def open_settings(mw: AnkiQt) -> None:
    _open_web_dialog(mw, "maxpro/settings", tr.maxpro_settings_title(), (600, 750))


def open_quality(mw: AnkiQt) -> None:
    _open_web_dialog(mw, "maxpro/quality", tr.maxpro_quality_title(), (1000, 750))


def open_exam(mw: AnkiQt) -> None:
    _open_web_dialog(mw, "maxpro/exam", tr.maxpro_exam_title(), (900, 750))


def open_calibration(mw: AnkiQt) -> None:
    # the calibration curve is part of the statistics screen
    aqt.dialogs.open("NewDeckStats", mw)


class WhyDialog(QDialog):
    """Write or edit the explanation of a note's answer."""

    def __init__(
        self,
        parent: QWidget,
        text: str,
        *,
        stored_in_field: bool,
        field_name: str,
    ) -> None:
        QDialog.__init__(self, parent)
        disable_help_button(self)
        self.setWindowTitle(tr.maxpro_why_dialog_title())
        layout = QVBoxLayout(self)
        hint = QLabel(tr.maxpro_why_dialog_hint())
        hint.setWordWrap(True)
        layout.addWidget(hint)
        self.editor = QPlainTextEdit()
        self.editor.setPlainText(text)
        self.editor.setMinimumSize(420, 160)
        layout.addWidget(self.editor)
        where = QLabel(
            tr.maxpro_why_stored_in_field(field=field_name)
            if stored_in_field
            else tr.maxpro_why_stored_locally()
        )
        where.setWordWrap(True)
        where.setStyleSheet("color: gray;")
        layout.addWidget(where)
        buttons = QDialogButtonBox(
            QDialogButtonBox.StandardButton.Save
            | QDialogButtonBox.StandardButton.Cancel
        )
        qconnect(buttons.accepted, self.accept)
        qconnect(buttons.rejected, self.reject)
        layout.addWidget(buttons)
        self.editor.setFocus()

    def text(self) -> str:
        return self.editor.toPlainText()
