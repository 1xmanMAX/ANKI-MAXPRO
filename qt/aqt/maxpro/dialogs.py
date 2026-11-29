# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

from __future__ import annotations

from typing import TYPE_CHECKING

import aqt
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
        self.web.load_sveltekit_page(page)
        layout = QVBoxLayout()
        layout.setContentsMargins(0, 0, 0, 0)
        layout.addWidget(self.web)
        self.setLayout(layout)
        restoreGeom(self, geom_key, default_size=default_size)
        self.show()

    def reject(self) -> None:
        if self.web:
            self.web.cleanup()
            self.web = None
        saveGeom(self, self.geom_key)
        QDialog.reject(self)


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
