<!--
Copyright: Anki Software, LLC and contributors
License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html
-->
<!-- Anki MaxPro: quick bulk add. Paste text, check and edit the preview,
     then create all notes in one undoable step. -->
<script lang="ts">
    import type { DeckNameId } from "@generated/anki/decks_pb";
    import {
        type MaxproBulkItem,
        MaxproBulkItem_Kind,
    } from "@generated/anki/maxpro_pb";
    import type { DeckAndNotetype } from "@generated/anki/notes_pb";
    import type { NotetypeNameId } from "@generated/anki/notetypes_pb";
    import { maxproAddBulkNotes, maxproParseBulkText } from "@generated/backend";
    import * as tr from "@generated/ftl";
    import { onDestroy } from "svelte";

    import { appendGenerated } from "../lib/ai";
    import { countItems, editItem, removeItem } from "../lib/bulk";
    import AiGenerate from "./AiGenerate.svelte";

    export let decks: DeckNameId[];
    export let notetypes: NotetypeNameId[];
    export let defaults: DeckAndNotetype;

    let text = "";
    let keepHtml = false;
    let deckId: bigint = defaults.deckId || (decks[0]?.id ?? 1n);
    let notetypeId: bigint = defaults.notetypeId || (notetypes[0]?.id ?? 0n);
    let clozeNotetypeId: bigint = 0n;
    let tags = "";
    let items: MaxproBulkItem[] = [];
    let status = "";
    let busy = false;

    let timer: ReturnType<typeof setTimeout> | undefined;
    let parseId = 0;

    async function parse(): Promise<void> {
        const id = ++parseId;
        const resp = await maxproParseBulkText({ text, keepHtml });
        if (id === parseId) {
            items = resp.items;
        }
    }

    function scheduleParse(): void {
        status = "";
        clearTimeout(timer);
        timer = setTimeout(parse, 250);
    }

    onDestroy(() => clearTimeout(timer));

    function onGenerated(cards: string): void {
        text = appendGenerated(text, cards);
        scheduleParse();
    }

    $: counts = countItems(items);

    function kindLabel(kind: MaxproBulkItem_Kind): string {
        switch (kind) {
            case MaxproBulkItem_Kind.CLOZE:
                return tr.maxproBulkAddKindCloze();
            case MaxproBulkItem_Kind.INVALID:
                return tr.maxproBulkAddKindInvalid();
            default:
                return tr.maxproBulkAddKindBasic();
        }
    }

    function onEdit(index: number, field: "front" | "back", event: Event): void {
        const value = (event.currentTarget as HTMLTextAreaElement).value;
        items = editItem(items, index, { [field]: value });
    }

    async function addNotes(): Promise<void> {
        busy = true;
        try {
            const resp = await maxproAddBulkNotes({
                deckId,
                basicNotetypeId: notetypeId,
                clozeNotetypeId,
                items,
                tags,
            });
            status = tr.maxproBulkAddAdded({ count: resp.count });
            text = "";
            items = [];
        } finally {
            busy = false;
        }
    }
</script>

<div class="bulk-add">
    <h1>{tr.maxproBulkAddTitle()}</h1>
    <p class="hint">{tr.maxproBulkAddHint()}</p>

    <AiGenerate onCards={onGenerated} />

    <label class="form-label" for="maxpro-bulk-text">{tr.maxproBulkAddText()}</label>
    <textarea
        id="maxpro-bulk-text"
        class="form-control"
        rows="8"
        bind:value={text}
        on:input={scheduleParse}
        placeholder={tr.maxproBulkAddPlaceholder()}
    ></textarea>
    <div class="form-check">
        <input
            id="maxpro-keep-html"
            class="form-check-input"
            type="checkbox"
            bind:checked={keepHtml}
            on:change={scheduleParse}
        />
        <label class="form-check-label" for="maxpro-keep-html">
            {tr.maxproBulkAddKeepHtml()}
        </label>
    </div>

    <div class="options">
        <label>
            {tr.maxproBulkAddDeck()}
            <select class="form-select" bind:value={deckId}>
                {#each decks as deck}
                    <option value={deck.id}>{deck.name}</option>
                {/each}
            </select>
        </label>
        <label>
            {tr.maxproBulkAddNotetype()}
            <select class="form-select" bind:value={notetypeId}>
                {#each notetypes as nt}
                    <option value={nt.id}>{nt.name}</option>
                {/each}
            </select>
        </label>
        <label>
            {tr.maxproBulkAddClozeNotetype()}
            <select class="form-select" bind:value={clozeNotetypeId}>
                <option value={0n}>{tr.maxproBulkAddClozeAuto()}</option>
                {#each notetypes as nt}
                    <option value={nt.id}>{nt.name}</option>
                {/each}
            </select>
        </label>
        <label>
            {tr.maxproBulkAddTags()}
            <input class="form-control" type="text" bind:value={tags} />
        </label>
    </div>

    {#if items.length === 0}
        <p class="empty">{status || tr.maxproBulkAddEmpty()}</p>
    {:else}
        <h2>{tr.maxproBulkAddPreview({ count: counts.valid })}</h2>
        <table class="preview">
            <thead>
                <tr>
                    <th>{tr.maxproBulkAddKind()}</th>
                    <th>{tr.maxproBulkAddFront()}</th>
                    <th>{tr.maxproBulkAddBack()}</th>
                    <th></th>
                </tr>
            </thead>
            <tbody>
                {#each items as item, index (index)}
                    <tr class:invalid={item.kind === MaxproBulkItem_Kind.INVALID}>
                        <td>
                            <span class="badge kind-{item.kind}">
                                {kindLabel(item.kind)}
                            </span>
                            <div class="line">
                                {tr.maxproBulkAddLine({ line: String(item.line) })}
                            </div>
                        </td>
                        <td>
                            <textarea
                                class="form-control"
                                rows="2"
                                value={item.front}
                                on:change={(e) => onEdit(index, "front", e)}
                            ></textarea>
                        </td>
                        <td>
                            <textarea
                                class="form-control"
                                rows="2"
                                value={item.back}
                                on:change={(e) => onEdit(index, "back", e)}
                            ></textarea>
                        </td>
                        <td>
                            <button
                                class="btn btn-sm btn-outline-secondary"
                                title={tr.maxproBulkAddRemove()}
                                on:click={() => (items = removeItem(items, index))}
                            >
                                ✕
                            </button>
                        </td>
                    </tr>
                {/each}
            </tbody>
        </table>
    {/if}

    <div class="footer">
        {#if counts.invalid > 0}
            <span class="skipped">
                {tr.maxproBulkAddSkipped({ count: counts.invalid })}
            </span>
        {/if}
        <button
            class="btn btn-primary"
            disabled={busy || counts.valid === 0}
            on:click={addNotes}
        >
            {tr.maxproBulkAddButton({ count: counts.valid })}
        </button>
    </div>
</div>

<style lang="scss">
    .bulk-add {
        max-width: 70em;
        margin: 0 auto;
    }
    h1 {
        font-size: 1.4em;
        margin-top: 0.8em;
    }
    h2 {
        font-size: 1.1em;
        margin-top: 1em;
    }
    .hint,
    .empty,
    .line {
        opacity: 0.75;
    }
    .line {
        font-size: 0.8em;
    }
    .options {
        display: grid;
        grid-template-columns: repeat(auto-fit, minmax(12em, 1fr));
        gap: 0.75em;
        margin: 1em 0;
    }
    .preview {
        width: 100%;
        border-collapse: collapse;
        th,
        td {
            padding: 0.25em;
            vertical-align: top;
        }
        th:nth-child(2),
        th:nth-child(3) {
            width: 42%;
        }
        tr.invalid textarea {
            border-color: var(--accent-danger, #dc3545);
        }
    }
    .badge {
        color: var(--canvas);
        background: var(--state-new, #3b82f6);
    }
    .kind-1 {
        background: var(--state-review, #16a34a);
    }
    .kind-2 {
        background: var(--accent-danger, #dc3545);
    }
    .footer {
        position: sticky;
        bottom: 0;
        display: flex;
        justify-content: flex-end;
        align-items: center;
        gap: 1em;
        padding: 0.75em 0;
        background: var(--canvas);
    }
    .skipped {
        color: var(--accent-danger, #dc3545);
    }
</style>
