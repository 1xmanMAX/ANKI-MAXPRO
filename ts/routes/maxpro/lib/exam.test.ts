// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

import { MaxproExamPlan_Day } from "@generated/anki/maxpro_pb";
import { expect, test } from "vitest";

import { forecastBars, isoDate } from "./exam";

test("isoDate pads and crosses month ends", () => {
    const d = new Date(2026, 0, 30);
    expect(isoDate(d)).toBe("2026-01-30");
    expect(isoDate(d, 3)).toBe("2026-02-02");
});

test("forecastBars scales to the busiest day", () => {
    const bars = forecastBars([
        new MaxproExamPlan_Day({ day: 0, reviews: 30, newCards: 10 }),
        new MaxproExamPlan_Day({ day: 1, reviews: 10, newCards: 10 }),
    ]);
    expect(bars[0]).toEqual({ day: 0, reviews: 75, newCards: 25, total: 40 });
    expect(bars[1].reviews + bars[1].newCards).toBe(50);
});

test("forecastBars handles empty days", () => {
    const bars = forecastBars([new MaxproExamPlan_Day({ day: 0 })]);
    expect(bars[0].total).toBe(0);
    expect(bars[0].reviews).toBe(0);
});
