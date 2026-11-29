# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""Anki MaxPro fork additions to the Qt GUI.

Upstream files only call setup() (from AnkiQt.setupHooks) and read the lists
in web.py and the name in branding.py; everything else lives in this package
and hooks into Anki through gui_hooks. See docs/maxpro/README-MAXPRO.md."""

from __future__ import annotations

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from aqt.main import AnkiQt


def setup(mw: AnkiQt) -> None:
    from aqt.maxpro.home import setup_home
    from aqt.maxpro.menu import setup_menu
    from aqt.maxpro.study import setup_study_features

    setup_menu(mw)
    setup_study_features(mw)
    setup_home(mw)
