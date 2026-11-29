# Copyright: Anki Software, LLC and contributors
# License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

"""Main screen additions and background upkeep:

- daily goal, streak and upcoming exams below the deck list;
- exam plans applied once per day;
- the side database shared through the media folder around each sync.

All through gui_hooks; deckbrowser.py and sync.py are unchanged."""

from __future__ import annotations

import datetime
import html
from typing import TYPE_CHECKING

from anki.decks import DeckId
from anki.maxpro import GoalStatus, MaxPro
from aqt import gui_hooks
from aqt.operations import CollectionOp, QueryOp
from aqt.utils import tr

if TYPE_CHECKING:
    from aqt.deckbrowser import DeckBrowser, DeckBrowserContent
    from aqt.main import AnkiQt

GOAL_BLOCK_ID = "maxpro-goal"

_STATUS_CLASS = {0: "met", 1: "grace", 2: "missed", 3: "pending"}

_STYLE = """
<style>
#maxpro-goal { margin: 1.2em auto 0; max-width: 32em; font-size: .9em; }
#maxpro-goal .bar { height: 6px; border-radius: 3px; background: rgba(128,128,128,.25);
  overflow: hidden; margin: .3em 0; }
#maxpro-goal .bar span { display: block; height: 100%; background: #8b5cf6; }
#maxpro-goal .days { display: flex; gap: 3px; justify-content: center; margin: .4em 0; }
#maxpro-goal .day { width: 12px; height: 12px; border-radius: 3px;
  background: rgba(128,128,128,.25); }
#maxpro-goal .day.met { background: #16a34a; }
#maxpro-goal .day.grace { background: #f59e0b; }
#maxpro-goal .day.pending { outline: 1px dashed #8b5cf6; }
#maxpro-goal .exam { opacity: .85; }
</style>
"""


def goal_html(
    status: GoalStatus,
    *,
    today_label: str,
    streak_label: str,
    grace_label: str,
    exam_lines: list[str],
) -> str:
    """Block shown below the deck list. Pure, for tests."""
    if not status.enabled and not exam_lines:
        return ""
    parts = [_STYLE, f'<div id="{GOAL_BLOCK_ID}">']
    if status.enabled:
        pct = min(100, round(100 * status.today / max(1, status.goal)))
        parts.append(f"<div>{html.escape(today_label)}</div>")
        parts.append(f'<div class="bar"><span style="width:{pct}%"></span></div>')
        parts.append(f"<div><b>{html.escape(streak_label)}</b>")
        if grace_label:
            parts.append(f" · {html.escape(grace_label)}")
        parts.append("</div>")
        days = "".join(
            f'<span class="day {_STATUS_CLASS.get(day.status, "missed")}" '
            f'title="{day.answers}"></span>'
            for day in reversed(status.history)
        )
        parts.append(f'<div class="days">{days}</div>')
    for line in exam_lines:
        parts.append(f'<div class="exam">{html.escape(line)}</div>')
    parts.append("</div>")
    return "".join(parts)


class Home:
    def __init__(self, mw: AnkiQt) -> None:
        self.mw = mw
        self.exams_applied_day: int | None = None

    def register(self) -> None:
        gui_hooks.deck_browser_will_render_content.append(self.on_render)
        gui_hooks.profile_did_open.append(self.on_profile_open)
        gui_hooks.sync_will_start.append(self.on_sync_will_start)
        gui_hooks.media_sync_did_start_or_stop.append(self.on_media_sync)

    # Deck browser

    def on_render(self, deck_browser: DeckBrowser, content: DeckBrowserContent) -> None:
        col = self.mw.col
        if not col:
            return
        mp = MaxPro(col)
        self.maybe_apply_exams(mp)
        status = mp.goal_status()
        exam_lines = [
            tr.maxpro_home_exam(deck=name, days=days)
            for name, days in self.upcoming_exams(mp)
        ]
        grace = (
            tr.maxpro_home_grace(
                used=str(status.grace_used), total=status.grace_days_per_week
            )
            if status.grace_days_per_week
            else ""
        )
        content.stats += goal_html(
            status,
            today_label=tr.maxpro_home_today(done=str(status.today), goal=str(status.goal)),
            streak_label=tr.maxpro_home_streak(days=status.streak),
            grace_label=grace,
            exam_lines=exam_lines,
        )

    def upcoming_exams(self, mp: MaxPro) -> list[tuple[str, int]]:
        """(deck name, days left) without loading the decks' cards, which
        the full plan in the exam page does."""
        col = self.mw.col
        # the start of Anki's current day, in local time
        today = datetime.datetime.fromtimestamp(col.sched.day_cutoff - 86400).date()
        out = []
        for target in mp.settings().exam_targets:
            try:
                exam = datetime.date.fromisoformat(target.date)
            except ValueError:
                continue
            days = (exam - today).days
            name = col.decks.name_if_exists(DeckId(target.deck_id))
            if name and days >= 0:
                out.append((name, days))
        return out

    def maybe_apply_exams(self, mp: MaxPro) -> None:
        today = self.mw.col.sched.today
        if self.exams_applied_day == today or not mp.settings().exam_targets:
            return
        self.exams_applied_day = today
        CollectionOp(
            parent=self.mw, op=lambda col: MaxPro(col).apply_exam_plans()
        ).run_in_background(initiator=self)

    # Sharing the side database through the media folder

    def sync_enabled(self) -> bool:
        return bool(self.mw.col) and MaxPro(self.mw.col).settings().sync_enabled

    def on_profile_open(self) -> None:
        self.exams_applied_day = None
        self.exchange(write_own=False)

    def on_sync_will_start(self) -> None:
        # runs before the collection sync; media sync then uploads the files
        if self.sync_enabled():
            try:
                MaxPro(self.mw.col).exchange_sync_data(write_own=True)
            except Exception as err:  # never block a sync
                print("maxpro: could not write sync files:", err)

    def on_media_sync(self, running: bool) -> None:
        if not running:
            self.exchange(write_own=False)

    def exchange(self, write_own: bool) -> None:
        if not self.sync_enabled():
            return
        QueryOp(
            parent=self.mw,
            op=lambda col: MaxPro(col).exchange_sync_data(write_own=write_own),
            success=lambda _: None,
        ).failure(
            lambda err: print("maxpro: sync exchange failed:", err)
        ).run_in_background()


_home: Home | None = None


def setup_home(mw: AnkiQt) -> Home:
    global _home
    _home = Home(mw)
    _home.register()
    return _home
