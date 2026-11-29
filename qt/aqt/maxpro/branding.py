# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""Single source of truth for the product name shown in the GUI.

"Anki" is a trademark of Anki Software LLC. The fork keeps the upstream name
until its owner decides otherwise; to rebrand, change PRODUCT_NAME here (see
docs/maxpro/README-MAXPRO.md for everything else a rebrand involves). Do not
use this for technical identifiers such as the data folder, the Qt
application name, AnkiWeb or the .apkg/.colpkg formats: changing those would
break existing profiles and compatibility.
"""

from __future__ import annotations

PRODUCT_NAME = "Anki"


def product_name() -> str:
    return PRODUCT_NAME


def window_title(profile_name: str | None = None) -> str:
    """Main window title, e.g. "User 1 - Anki"."""
    if profile_name:
        return f"{profile_name} - {PRODUCT_NAME}"
    return PRODUCT_NAME
