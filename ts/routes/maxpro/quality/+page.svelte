<!--
Copyright: Anki Software, LLC and contributors
License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html
-->
<!-- Anki MaxPro: card quality review ("20 rules"). -->
<script lang="ts">
    import "../maxpro-base.scss";

    import {
        type MaxproQualityIssue,
        MaxproQualityIssue_Kind as Kind,
        MaxproQualityActionRequest_Action as Action,
    } from "@generated/anki/maxpro_pb";
    import { maxproQualityAction, maxproQualityReport } from "@generated/backend";
    import * as tr from "@generated/ftl";
    import { bridgeCommand } from "@tslib/bridgecommand";

    import {
        countByKind,
        filterByKind,
        selectAll,
        selectedNoteIds,
        toggle,
    } from "../lib/quality";
    import type { PageData } from "./$types";

    export let data: PageData;

    let report = data.report;
    let search = "";
    let kindFilter: Kind | null = null;
    let selected = new Set<number>();
    let status = "";
    let busy = false;

    $: shown = filterByKind(report.issues, kindFilter);
    $: counts = countByKind(report.issues);

    function reason(issue: MaxproQualityIssue): string {
        switch (issue.kind) {
            case Kind.LONG_QUESTION:
                return tr.maxproQualityKindLongQuestion({ chars: String(issue.value) });
            case Kind.LONG_ANSWER:
                return tr.maxproQualityKindLongAnswer({ chars: String(issue.value) });
            case Kind.ENUMERATION:
                return tr.maxproQualityKindEnumeration({ items: String(issue.value) });
            case Kind.YES_NO:
                return tr.maxproQualityKindYesNo();
            case Kind.AMBIGUOUS:
                return tr.maxproQualityKindAmbiguous();
            case Kind.NEAR_DUPLICATE:
                return tr.maxproQualityKindNearDuplicate({
                    percent: String(issue.value),
                });
            case Kind.LEECH:
                return tr.maxproQualityKindLeech({ lapses: String(issue.value) });
        }
        return "";
    }

    function shortReason(kind: Kind): string {
        switch (kind) {
            case Kind.LONG_QUESTION:
                return tr.maxproQualityShortLongQuestion();
            case Kind.LONG_ANSWER:
                return tr.maxproQualityShortLongAnswer();
            case Kind.ENUMERATION:
                return tr.maxproQualityShortEnumeration();
            case Kind.YES_NO:
                return tr.maxproQualityShortYesNo();
            case Kind.AMBIGUOUS:
                return tr.maxproQualityShortAmbiguous();
            case Kind.NEAR_DUPLICATE:
                return tr.maxproQualityShortNearDuplicate();
            case Kind.LEECH:
                return tr.maxproQualityShortLeech();
        }
        return "";
    }

    async function run(): Promise<void> {
        busy = true;
        try {
            report = await maxproQualityReport({ search, limit: 0 });
            selected = new Set();
            status = "";
        } finally {
            busy = false;
        }
    }

    async function act(action: Action, noteIds: bigint[]): Promise<void> {
        if (noteIds.length === 0) {
            return;
        }
        busy = true;
        try {
            const out = await maxproQualityAction({ action, noteIds, tag: "" });
            status = tr.maxproQualityDone({ count: out.count });
        } finally {
            busy = false;
        }
    }

    function edit(noteId: bigint): void {
        bridgeCommand(`maxpro:edit:${noteId}`);
    }
</script>

<div class="quality">
    <h1>{tr.maxproQualityTitle()}</h1>
    <p class="hint">{tr.maxproQualityHint()}</p>

    <form class="search" on:submit|preventDefault={run}>
        <input
            class="form-control"
            type="text"
            placeholder={tr.maxproQualitySearch()}
            bind:value={search}
        />
        <button class="btn btn-primary" disabled={busy} type="submit">
            {tr.maxproQualityRun()}
        </button>
    </form>

    <p class="summary">
        {tr.maxproQualityChecked({ count: report.notesChecked })}
        {#if report.truncated}{tr.maxproQualityTruncated()}{/if}
    </p>

    {#if report.issues.length === 0}
        <p class="empty">{tr.maxproQualityEmpty()}</p>
    {:else}
        <div class="kinds">
            <button
                class="btn btn-sm"
                class:btn-secondary={kindFilter === null}
                on:click={() => ((kindFilter = null), (selected = new Set()))}
            >
                {report.issues.length}
            </button>
            {#each counts as { kind, count }}
                <button
                    class="btn btn-sm"
                    class:btn-secondary={kindFilter === kind}
                    on:click={() => ((kindFilter = kind), (selected = new Set()))}
                >
                    {shortReason(kind)} · {count}
                </button>
            {/each}
        </div>

        <div class="bulk">
            <label class="form-check">
                <input
                    class="form-check-input"
                    type="checkbox"
                    checked={selected.size > 0 && selected.size === shown.length}
                    on:change={() => (selected = selectAll(shown.length, selected))}
                />
                {tr.maxproQualitySelectAll()}
            </label>
            <button
                class="btn btn-sm btn-outline-secondary"
                disabled={busy || selected.size === 0}
                on:click={() => act(Action.TAG, selectedNoteIds(shown, selected))}
            >
                {tr.maxproQualityTag()}
            </button>
            <button
                class="btn btn-sm btn-outline-secondary"
                disabled={busy || selected.size === 0}
                on:click={() => act(Action.SUSPEND, selectedNoteIds(shown, selected))}
            >
                {tr.maxproQualitySuspend()}
            </button>
            <span class="status">{status}</span>
        </div>

        <table class="issues">
            <thead>
                <tr>
                    <th></th>
                    <th>{tr.maxproQualityQuestion()}</th>
                    <th>{tr.maxproQualityReason()}</th>
                    <th></th>
                </tr>
            </thead>
            <tbody>
                {#each shown as issue, index (`${issue.noteId}-${issue.kind}`)}
                    <tr>
                        <td>
                            <input
                                class="form-check-input"
                                type="checkbox"
                                checked={selected.has(index)}
                                on:change={() => (selected = toggle(selected, index))}
                            />
                        </td>
                        <td class="question">{issue.question}</td>
                        <td>
                            <span class="badge kind-{issue.kind}">
                                {shortReason(issue.kind)}
                            </span>
                            <div class="reason">{reason(issue)}</div>
                        </td>
                        <td class="actions">
                            <button
                                class="btn btn-sm btn-outline-primary"
                                on:click={() => edit(issue.noteId)}
                            >
                                {tr.maxproQualityEdit()}
                            </button>
                            {#if issue.otherNoteId}
                                <button
                                    class="btn btn-sm btn-outline-secondary"
                                    on:click={() => edit(issue.otherNoteId)}
                                >
                                    {tr.maxproQualityEditOther()}
                                </button>
                            {/if}
                            <button
                                class="btn btn-sm btn-outline-secondary"
                                disabled={busy}
                                on:click={() => act(Action.TAG, [issue.noteId])}
                            >
                                {tr.maxproQualityTag()}
                            </button>
                            <button
                                class="btn btn-sm btn-outline-secondary"
                                disabled={busy}
                                on:click={() => act(Action.SUSPEND, [issue.noteId])}
                            >
                                {tr.maxproQualitySuspend()}
                            </button>
                        </td>
                    </tr>
                {/each}
            </tbody>
        </table>
    {/if}
</div>

<style lang="scss">
    .quality {
        max-width: 75em;
        margin: 0 auto;
    }
    h1 {
        font-size: 1.4em;
        margin-top: 0.8em;
    }
    .hint,
    .summary,
    .empty,
    .reason {
        opacity: 0.8;
    }
    .reason {
        font-size: 0.85em;
    }
    .search {
        display: flex;
        gap: 0.5em;
        margin: 0.8em 0;
    }
    .kinds,
    .bulk {
        display: flex;
        flex-wrap: wrap;
        gap: 0.4em;
        align-items: center;
        margin: 0.5em 0;
    }
    .issues {
        width: 100%;
        border-collapse: collapse;
        td,
        th {
            padding: 0.35em;
            vertical-align: top;
            border-bottom: 1px solid var(--border-subtle, #ddd);
        }
        .question {
            width: 40%;
        }
        .actions {
            white-space: nowrap;
            button {
                margin: 0 0.15em 0.2em 0;
            }
        }
    }
    .badge {
        color: var(--canvas);
        background: #8b5cf6;
    }
    .kind-6 {
        background: var(--accent-danger, #dc3545);
    }
    .kind-5,
    .kind-4 {
        background: #f59e0b;
    }
</style>
