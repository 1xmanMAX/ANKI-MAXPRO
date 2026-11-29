// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

import { MaxproQualityIssue, MaxproQualityIssue_Kind } from "@generated/anki/maxpro_pb";
import { expect, test } from "vitest";

import { countByKind, filterByKind, selectAll, selectedNoteIds, toggle } from "./quality";

const issues = [
    new MaxproQualityIssue({ kind: MaxproQualityIssue_Kind.YES_NO, noteId: 1n }),
    new MaxproQualityIssue({ kind: MaxproQualityIssue_Kind.LEECH, noteId: 2n }),
    new MaxproQualityIssue({ kind: MaxproQualityIssue_Kind.YES_NO, noteId: 3n }),
    new MaxproQualityIssue({ kind: MaxproQualityIssue_Kind.LONG_ANSWER, noteId: 1n }),
];

test("countByKind keeps first-seen order", () => {
    expect(countByKind(issues)).toEqual([
        { kind: MaxproQualityIssue_Kind.YES_NO, count: 2 },
        { kind: MaxproQualityIssue_Kind.LEECH, count: 1 },
        { kind: MaxproQualityIssue_Kind.LONG_ANSWER, count: 1 },
    ]);
});

test("filterByKind returns all for null", () => {
    expect(filterByKind(issues, null)).toHaveLength(4);
    expect(filterByKind(issues, MaxproQualityIssue_Kind.LEECH)).toHaveLength(1);
});

test("selectedNoteIds deduplicates notes with several issues", () => {
    expect(selectedNoteIds(issues, new Set([0, 3, 1]))).toEqual([1n, 2n]);
});

test("toggle and selectAll", () => {
    expect([...toggle(new Set([1]), 1)]).toEqual([]);
    expect([...toggle(new Set(), 2)]).toEqual([2]);
    expect([...selectAll(3, new Set([0]))]).toEqual([0, 1, 2]);
    expect([...selectAll(2, new Set([0, 1]))]).toEqual([]);
});
