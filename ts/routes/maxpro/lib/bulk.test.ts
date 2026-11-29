// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

import { MaxproBulkItem, MaxproBulkItem_Kind } from "@generated/anki/maxpro_pb";
import { expect, test } from "vitest";

import { countItems, editItem, kindFor, removeItem } from "./bulk";

function item(front: string, back: string, kind: MaxproBulkItem_Kind, line = 1): MaxproBulkItem {
    return new MaxproBulkItem({ front, back, kind, line });
}

test("kindFor classifies cloze, basic and incomplete items", () => {
    expect(kindFor("{{c1::Paris}} is in France", "")).toBe(MaxproBulkItem_Kind.CLOZE);
    expect(kindFor("capital", "Paris")).toBe(MaxproBulkItem_Kind.BASIC);
    expect(kindFor("capital", "  ")).toBe(MaxproBulkItem_Kind.INVALID);
    expect(kindFor("", "Paris")).toBe(MaxproBulkItem_Kind.INVALID);
});

test("editing the missing answer turns an invalid item into a basic one", () => {
    const items = [item("lonely", "", MaxproBulkItem_Kind.INVALID, 3)];

    const edited = editItem(items, 0, { back: "answer" });

    expect(edited[0].kind).toBe(MaxproBulkItem_Kind.BASIC);
    expect(edited[0].back).toBe("answer");
    expect(edited[0].line).toBe(3);
    // original list is not mutated
    expect(items[0].back).toBe("");
});

test("editing an out-of-range index leaves the list unchanged", () => {
    const items = [item("a", "b", MaxproBulkItem_Kind.BASIC)];

    expect(editItem(items, 5, { front: "x" })).toBe(items);
});

test("removeItem and countItems keep the counts consistent", () => {
    const items = [
        item("a", "b", MaxproBulkItem_Kind.BASIC),
        item("bad", "", MaxproBulkItem_Kind.INVALID),
        item("{{c1::x}}", "", MaxproBulkItem_Kind.CLOZE),
    ];

    expect(countItems(items)).toEqual({ valid: 2, invalid: 1 });
    expect(countItems(removeItem(items, 1))).toEqual({ valid: 2, invalid: 0 });
});
