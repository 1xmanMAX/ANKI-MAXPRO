# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""Web pages and backend methods the fork exposes to its Svelte pages.
mediasrv.py merges these lists into its own, so upstream additions there do
not conflict with ours."""

from __future__ import annotations

# first path segment of the fork's SvelteKit routes (ts/routes/maxpro/...)
SVELTEKIT_ROUTES = ["maxpro"]

# MaxproService methods callable from web pages
EXPOSED_BACKEND_METHODS = [
    "maxpro_parse_bulk_text",
    "maxpro_add_bulk_notes",
    "maxpro_get_settings",
    "maxpro_set_settings",
    "maxpro_calibration",
    "maxpro_quality_report",
    "maxpro_quality_action",
    "maxpro_exam_plans",
    "maxpro_set_exam_target",
]
