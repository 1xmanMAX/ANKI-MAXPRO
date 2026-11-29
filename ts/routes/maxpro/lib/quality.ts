// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

// Anki MaxPro: helpers for the card quality review page. The checks run in
// the Rust backend (rslib/src/maxpro/quality.rs).

import type { MaxproQualityIssue, MaxproQualityIssue_Kind } from "@generated/anki/maxpro_pb";

export interface KindCount {
    kind: MaxproQualityIssue_Kind;
    count: number;
}

/** Number of issues of each kind, in the order kinds first appear. */
export function countByKind(issues: MaxproQualityIssue[]): KindCount[] {
    const counts = new Map<MaxproQualityIssue_Kind, number>();
    for (const issue of issues) {
        counts.set(issue.kind, (counts.get(issue.kind) ?? 0) + 1);
    }
    return [...counts].map(([kind, count]) => ({ kind, count }));
}

/** Issues of the given kind, or all of them for null. */
export function filterByKind(
    issues: MaxproQualityIssue[],
    kind: MaxproQualityIssue_Kind | null,
): MaxproQualityIssue[] {
    return kind === null ? issues : issues.filter((i) => i.kind === kind);
}

/** Distinct note ids of the selected issues. */
export function selectedNoteIds(
    issues: MaxproQualityIssue[],
    selected: Set<number>,
): bigint[] {
    const ids = new Set<bigint>();
    issues.forEach((issue, index) => {
        if (selected.has(index)) {
            ids.add(issue.noteId);
        }
    });
    return [...ids];
}

export function toggle(selected: Set<number>, index: number): Set<number> {
    const next = new Set(selected);
    if (next.has(index)) {
        next.delete(index);
    } else {
        next.add(index);
    }
    return next;
}

export function selectAll(count: number, selected: Set<number>): Set<number> {
    return selected.size === count ? new Set() : new Set([...Array(count).keys()]);
}
