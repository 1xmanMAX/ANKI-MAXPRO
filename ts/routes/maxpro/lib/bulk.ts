// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

// Anki MaxPro: editing logic for the quick bulk add preview. Parsing itself
// happens in the Rust backend (rslib/src/maxpro/bulk.rs); this module only
// keeps the preview consistent while the user edits it.

import { MaxproBulkItem, MaxproBulkItem_Kind } from "@generated/anki/maxpro_pb";

const CLOZE_RE = /\{\{c\d+::[\s\S]+?\}\}/i;

/** Kind of an edited item, using the same rules as the backend parser:
 * text with a numbered cloze is a cloze; otherwise front and back are
 * required. */
export function kindFor(front: string, back: string): MaxproBulkItem_Kind {
    if (CLOZE_RE.test(front)) {
        return MaxproBulkItem_Kind.CLOZE;
    }
    if (front.trim() === "" || back.trim() === "") {
        return MaxproBulkItem_Kind.INVALID;
    }
    return MaxproBulkItem_Kind.BASIC;
}

/** Return a copy of `items` with item `index` edited and its kind
 * re-evaluated. Out-of-range indices leave the list unchanged. */
export function editItem(
    items: MaxproBulkItem[],
    index: number,
    patch: { front?: string; back?: string },
): MaxproBulkItem[] {
    if (index < 0 || index >= items.length) {
        return items;
    }
    return items.map((item, i) => {
        if (i !== index) {
            return item;
        }
        const front = patch.front ?? item.front;
        const back = patch.back ?? item.back;
        return new MaxproBulkItem({ ...item, front, back, kind: kindFor(front, back) });
    });
}

export function removeItem(items: MaxproBulkItem[], index: number): MaxproBulkItem[] {
    return items.filter((_, i) => i !== index);
}

export interface BulkCounts {
    valid: number;
    invalid: number;
}

export function countItems(items: MaxproBulkItem[]): BulkCounts {
    const invalid = items.filter((i) => i.kind === MaxproBulkItem_Kind.INVALID).length;
    return { valid: items.length - invalid, invalid };
}
