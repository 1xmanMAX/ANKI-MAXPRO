<!--
Copyright: Anki Software, LLC and contributors
License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html
-->
<script lang="ts">
    import type { Pronunciation } from "@generated/anki/media_pb";
    import { addMediaFromUrl, fetchPronunciations, openLink } from "@generated/backend";
    import * as tr from "@generated/ftl";
    import { getSelection } from "@tslib/cross-browser";
    import { getColConfig, setColConfig } from "@tslib/profile";
    import { getPlatformString } from "@tslib/shortcuts";
    import { tick } from "svelte";

    import Icon from "#lib/components/Icon.svelte";
    import IconButton from "#lib/components/IconButton.svelte";
    import { playIcon, pronunciationIcon } from "#lib/components/icons.js";
    import Popover from "#lib/components/Popover.svelte";
    import Shortcut from "#lib/components/Shortcut.svelte";
    import WithFloating from "#lib/components/WithFloating.svelte";

    import { context as noteEditorContext } from "../NoteEditor.svelte";
    import { setFormat } from "../old-editor-adapter";
    import type { RichTextInputAPI } from "../rich-text-input";
    import { editingInputIsRichText } from "../rich-text-input";
    import {
        creditLine,
        downloadUrl,
        guessLookupWord,
        normalizeStoredLanguage,
        PRONUNCIATION_LANG_CONFIG_KEY,
        PRONUNCIATION_LANGUAGES,
    } from "./pronunciation";

    const { focusedInput } = noteEditorContext.get();
    const keyCombination = "F6";

    $: disabled = !$focusedInput || !editingInputIsRichText($focusedInput);

    let showFloating = false;
    let word = "";
    let lang = "";
    let searching = false;
    let searched = false;
    let inserting = "";
    let audio: Pronunciation[] = [];
    let ipa: string[] = [];
    let wordInput: HTMLInputElement;
    let player: HTMLAudioElement | null = null;

    // Typing in the popover takes focus away from the field, so remember which
    // field it was opened for. The editable itself remembers the caret position
    // on blur and restores it when refocused.
    let target: RichTextInputAPI | null = null;

    async function loadLanguage(): Promise<string> {
        try {
            return normalizeStoredLanguage(
                await getColConfig(PRONUNCIATION_LANG_CONFIG_KEY),
            );
        } catch {
            return normalizeStoredLanguage(null);
        }
    }

    async function open(): Promise<void> {
        if (disabled) {
            return;
        }
        target = $focusedInput as RichTextInputAPI;
        const element = await target.element;
        const selected = getSelection(element)?.toString() ?? "";
        word = guessLookupWord(selected || element.innerText);
        if (!lang) {
            lang = await loadLanguage();
        }
        audio = [];
        ipa = [];
        searched = false;
        showFloating = true;
        await tick();
        wordInput?.focus();
        wordInput?.select();
        if (word) {
            await search();
        }
    }

    function close(): void {
        showFloating = false;
        player?.pause();
    }

    async function search(): Promise<void> {
        const query = word.trim();
        if (!query || searching) {
            return;
        }
        searching = true;
        try {
            const resp = await fetchPronunciations({
                word: query,
                lang,
                maxResults: 5,
                // Inserting downloads only the chosen recording, via addMediaFromUrl.
                addToMedia: false,
                preferMp3: false,
            });
            audio = resp.audio;
            ipa = resp.ipa;
            searched = true;
            setColConfig(PRONUNCIATION_LANG_CONFIG_KEY, lang).catch(() => {});
        } finally {
            searching = false;
        }
    }

    function play(item: Pronunciation): void {
        player?.pause();
        player = new Audio(downloadUrl(item));
        player.play().catch(() => {
            // Fall back to the original file if the transcode isn't available.
            player = new Audio(item.url);
            player.play().catch(() => {});
        });
    }

    async function insertHtml(html: string): Promise<void> {
        if (!target) {
            return;
        }
        const element = await target.element;
        element.focus();
        setFormat("inserthtml", html);
    }

    async function insertAudio(item: Pronunciation): Promise<void> {
        inserting = item.url;
        try {
            let resp = await addMediaFromUrl({ url: downloadUrl(item) });
            if (!resp.filename && item.mp3Url && item.mp3Url !== item.url) {
                resp = await addMediaFromUrl({ url: item.url });
            }
            if (resp.filename) {
                await insertHtml(`[sound:${resp.filename}]`);
            } else if (resp.error) {
                alert(resp.error);
            }
        } finally {
            inserting = "";
        }
    }

    async function insertIpa(value: string): Promise<void> {
        const span = document.createElement("span");
        span.textContent = value;
        await insertHtml(span.innerHTML);
    }

    function onKeydown(event: KeyboardEvent): void {
        if (event.key === "Enter") {
            event.preventDefault();
            search();
        } else if (event.key === "Escape") {
            event.preventDefault();
            close();
        }
    }
</script>

<WithFloating show={showFloating} keepOnKeyup inline on:close={close}>
    <IconButton
        slot="reference"
        tooltip="{tr.editingPronunciationTooltip()} ({getPlatformString(
            keyCombination,
        )})"
        iconSize={70}
        {disabled}
        on:click={() => (showFloating ? close() : open())}
    >
        <Icon icon={pronunciationIcon} />
    </IconButton>

    <Popover slot="floating">
        <!-- svelte-ignore a11y-no-static-element-interactions -->
        <div class="pronunciation" on:keydown={onKeydown}>
            <div class="query">
                <input
                    bind:this={wordInput}
                    bind:value={word}
                    class="form-control form-control-sm"
                    placeholder={tr.editingPronunciationWord()}
                    aria-label={tr.editingPronunciationWord()}
                />
                <select
                    bind:value={lang}
                    class="form-select form-select-sm"
                    aria-label={tr.editingPronunciationLanguage()}
                >
                    {#each PRONUNCIATION_LANGUAGES as [code, name]}
                        <option value={code}>{name}</option>
                    {/each}
                </select>
                <button
                    class="btn btn-sm btn-primary"
                    disabled={searching || !word.trim()}
                    on:click={search}
                >
                    {searching
                        ? tr.editingPronunciationSearching()
                        : tr.editingPronunciationSearch()}
                </button>
            </div>

            {#if ipa.length}
                <div class="ipa">
                    {#each ipa as value}
                        <button
                            class="btn btn-sm btn-outline-secondary"
                            title={tr.editingPronunciationInsert()}
                            on:click={() => insertIpa(value)}
                        >
                            {value}
                        </button>
                    {/each}
                </div>
            {/if}

            {#if audio.length}
                <ul class="results">
                    {#each audio as item (item.url)}
                        <li>
                            <button
                                class="btn btn-sm btn-outline-secondary play"
                                title={tr.editingPronunciationPlay()}
                                aria-label={tr.editingPronunciationPlay()}
                                on:click={() => play(item)}
                            >
                                <Icon icon={playIcon} />
                            </button>
                            <div class="details">
                                <div class="file">{item.sourceFile}</div>
                                <a
                                    class="credit"
                                    href={item.pageUrl}
                                    on:click|preventDefault={() =>
                                        openLink({ val: item.pageUrl })}
                                >
                                    {creditLine(item)}
                                </a>
                            </div>
                            <button
                                class="btn btn-sm btn-primary"
                                disabled={inserting !== ""}
                                on:click={() => insertAudio(item)}
                            >
                                {tr.editingPronunciationInsert()}
                            </button>
                        </li>
                    {/each}
                </ul>
                <p class="note">{tr.editingPronunciationCredit()}</p>
            {:else if searched && !searching}
                <p class="note">{tr.editingPronunciationNoResults()}</p>
            {/if}
        </div>
    </Popover>
</WithFloating>

<Shortcut {keyCombination} on:action={open} />

<style lang="scss">
    .pronunciation {
        display: flex;
        flex-direction: column;
        gap: 0.5rem;
        padding: 0.5rem;
        width: min(28rem, 90vw);
    }

    .query {
        display: flex;
        gap: 0.25rem;

        input {
            flex: 1 1 auto;
            min-width: 0;
        }

        select {
            flex: 0 0 8rem;
        }
    }

    .ipa {
        display: flex;
        flex-wrap: wrap;
        gap: 0.25rem;
    }

    .results {
        list-style: none;
        margin: 0;
        padding: 0;
        display: flex;
        flex-direction: column;
        gap: 0.375rem;

        li {
            display: flex;
            align-items: center;
            gap: 0.5rem;
        }
    }

    .play {
        display: flex;
        align-items: center;
        line-height: 1;
    }

    .details {
        flex: 1 1 auto;
        min-width: 0;
        font-size: 0.85em;

        .file,
        .credit {
            display: block;
            overflow: hidden;
            text-overflow: ellipsis;
            white-space: nowrap;
        }

        .credit {
            color: var(--fg-subtle);
        }
    }

    .note {
        margin: 0;
        font-size: 0.8em;
        color: var(--fg-subtle);
    }
</style>
