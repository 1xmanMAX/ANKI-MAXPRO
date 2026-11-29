// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

// Anki MaxPro: helpers for the exam mode page. Planning happens in the
// Rust backend (rslib/src/maxpro/exam.rs).

import type { MaxproExamPlan_Day } from "@generated/anki/maxpro_pb";

/** Local date as YYYY-MM-DD, `days` from `from`. */
export function isoDate(from: Date, days = 0): string {
    const d = new Date(from.getFullYear(), from.getMonth(), from.getDate() + days);
    const mm = String(d.getMonth() + 1).padStart(2, "0");
    const dd = String(d.getDate()).padStart(2, "0");
    return `${d.getFullYear()}-${mm}-${dd}`;
}

export interface Bar {
    day: number;
    /** Heights as percentages of the tallest day. */
    reviews: number;
    newCards: number;
    total: number;
}

/** Stacked bar heights for the forecast chart. */
export function forecastBars(days: MaxproExamPlan_Day[]): Bar[] {
    const max = Math.max(1, ...days.map((d) => d.reviews + d.newCards));
    return days.map((d) => ({
        day: d.day,
        reviews: (100 * d.reviews) / max,
        newCards: (100 * d.newCards) / max,
        total: d.reviews + d.newCards,
    }));
}
