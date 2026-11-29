# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""HTML/JS snippets the fork injects into the reviewer. Pure functions, so
escaping can be unit tested without a web view."""

from __future__ import annotations

import html
import json
from collections.abc import Sequence

WHY_BLOCK_ID = "maxpro-why"
CONFIDENCE_BAR_ID = "maxpro-conf"

_WHY_STYLE = """
<style>
#maxpro-why { margin: 1.5em auto 0; max-width: 40em; text-align: start;
  font-size: 0.85em; }
#maxpro-why .maxpro-why-text { border-inline-start: 3px solid #8b5cf6;
  padding: 0.3em 0.8em; margin: 0.3em 0 0.6em; opacity: 0.9; }
#maxpro-why .maxpro-why-head { font-weight: bold; opacity: 0.7; }
#maxpro-why button { font-size: 0.9em; }
</style>
"""


def text_to_html(text: str) -> str:
    return html.escape(text).replace("\n", "<br>")


def why_block_inner(text: str, heading: str, button_label: str) -> str:
    parts = []
    if text.strip():
        parts.append(f'<div class="maxpro-why-head">{html.escape(heading)}</div>')
        parts.append(f'<div class="maxpro-why-text">{text_to_html(text)}</div>')
    parts.append(
        f"<button onclick=\"pycmd('maxpro:why');return false;\">"
        f"{html.escape(button_label)}</button>"
    )
    return "".join(parts)


def why_block_html(text: str, heading: str, button_label: str) -> str:
    """Block appended below the answer: the saved explanation, if any, and a
    button to write or edit it."""
    inner = why_block_inner(text, heading, button_label)
    return f'{_WHY_STYLE}<div id="{WHY_BLOCK_ID}">{inner}</div>'


def why_block_update_js(text: str, heading: str, button_label: str) -> str:
    inner = why_block_inner(text, heading, button_label)
    return (
        f"(function(){{var e=document.getElementById({json.dumps(WHY_BLOCK_ID)});"
        f"if(e){{e.innerHTML={json.dumps(inner)};}}}})();"
    )


def confidence_bar_js(
    prompt: str, tooltip: str, levels: Sequence[tuple[int, str]]
) -> str:
    """JS that adds confidence buttons next to the Show Answer button in the
    reviewer's bottom bar. Each button sends pycmd('maxpro:conf:<percent>')."""
    buttons = "".join(
        f"<button class=\"maxpro-conf-btn\" title=\"{html.escape(tooltip)}\" "
        f"onclick=\"pycmd('maxpro:conf:{percent}');\">"
        f"<span class=\"maxpro-conf-key\">{index + 1}</span> {html.escape(label)}"
        f'<span class="stattxt">{percent}%</span></button>'
        for index, (percent, label) in enumerate(levels)
    )
    bar = (
        "<style>#maxpro-conf{display:inline-flex;align-items:center;gap:4px;"
        "margin-inline-end:12px;vertical-align:middle;}"
        "#maxpro-conf .maxpro-conf-label{opacity:.7;font-size:.85em;}"
        "#maxpro-conf .maxpro-conf-btn{min-width:0;padding:2px 8px;}"
        "#maxpro-conf .maxpro-conf-key{opacity:.5;font-size:.8em;}"
        "#maxpro-conf .stattxt{display:block;}</style>"
        f'<span class="maxpro-conf-label">{html.escape(prompt)}</span>{buttons}'
    )
    return (
        "(function(){var m=document.getElementById('middle');if(!m){return;}"
        f"var old=document.getElementById({json.dumps(CONFIDENCE_BAR_ID)});"
        "if(old){old.remove();}"
        "var t=m.querySelector('table');"
        "if(t){t.style.display='inline-table';t.style.verticalAlign='middle';}"
        "var d=document.createElement('span');"
        f"d.id={json.dumps(CONFIDENCE_BAR_ID)};d.innerHTML={json.dumps(bar)};"
        "m.insertBefore(d,m.firstChild);})();"
    )
