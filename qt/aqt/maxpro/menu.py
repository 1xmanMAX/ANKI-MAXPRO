# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

from __future__ import annotations

from typing import TYPE_CHECKING

from aqt.maxpro import dialogs
from aqt.qt import *
from aqt.utils import tr

if TYPE_CHECKING:
    from aqt.main import AnkiQt

BULK_ADD_SHORTCUT = "Ctrl+Shift+B"


def open_ai_settings(mw: AnkiQt) -> None:
    from aqt.maxpro.ai_bridge import AiSettingsDialog

    AiSettingsDialog(mw).exec()


def setup_menu(mw: AnkiQt) -> QMenu:
    """Add Tools > MaxPro, built in code so forms/main.ui stays untouched."""
    menu = QMenu(tr.maxpro_menu(), mw)
    bulk = menu.addAction(tr.maxpro_menu_bulk_add())
    bulk.setShortcut(QKeySequence(BULK_ADD_SHORTCUT))
    qconnect(bulk.triggered, lambda: dialogs.open_bulk_add(mw))
    quality = menu.addAction(tr.maxpro_menu_quality())
    qconnect(quality.triggered, lambda: dialogs.open_quality(mw))
    exam = menu.addAction(tr.maxpro_menu_exam())
    qconnect(exam.triggered, lambda: dialogs.open_exam(mw))
    calibration = menu.addAction(tr.maxpro_menu_calibration())
    qconnect(calibration.triggered, lambda: dialogs.open_calibration(mw))
    menu.addSeparator()
    settings = menu.addAction(tr.maxpro_menu_settings())
    qconnect(settings.triggered, lambda: dialogs.open_settings(mw))
    ai_settings = menu.addAction(tr.maxpro_menu_ai_settings())
    qconnect(ai_settings.triggered, lambda: open_ai_settings(mw))
    mw.form.menuTools.addSeparator()
    mw.form.menuTools.addMenu(menu)
    mw.maxpro_menu = menu  # type: ignore[attr-defined]
    return menu
