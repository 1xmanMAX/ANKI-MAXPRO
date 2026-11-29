<!--
Copyright: Anki Software, LLC and contributors
License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html
-->
<!-- Anki MaxPro: generate cards with an AI provider from pasted text or a
     PDF/Markdown file. The result is handed to the bulk add text box, so
     every card goes through the usual preview. -->
<script lang="ts">
    import * as tr from "@generated/ftl";
    import { bridgeCommand, bridgeCommandsAvailable } from "@tslib/bridgecommand";
    import { onDestroy, onMount } from "svelte";

    import { type AiPublicConfig, aiReady, toBridgeResult } from "../lib/ai";

    /** Called with the generated cards in bulk add format. */
    export let onCards: (text: string) => void;

    let source = "";
    let busy = false;
    let status = "";
    let error = "";
    let config: AiPublicConfig | null = null;

    $: ready = aiReady(config);

    function loadConfig(): void {
        if (bridgeCommandsAvailable()) {
            bridgeCommand<AiPublicConfig>("maxpro:ai:config", (c) => (config = c));
        }
    }

    onMount(() => {
        const w = window as unknown as Record<string, unknown>;
        w.maxproAiResult = (value: unknown) => {
            busy = false;
            const result = toBridgeResult(value);
            if (result.ok) {
                error = "";
                status = "";
                onCards(result.text);
            } else {
                error = result.error;
            }
        };
        w.maxproAiFile = (value: unknown) => {
            const result = toBridgeResult(value);
            if (result.ok) {
                source = result.text;
                error = "";
                status = tr.maxproAiFileLoaded({ name: result.name });
            } else {
                error = result.error;
            }
        };
        w.maxproAiConfig = (value: unknown) => {
            config = value as AiPublicConfig;
        };
        loadConfig();
    });

    onDestroy(() => {
        const w = window as unknown as Record<string, unknown>;
        delete w.maxproAiResult;
        delete w.maxproAiFile;
        delete w.maxproAiConfig;
    });

    function generate(): void {
        busy = true;
        error = "";
        status = tr.maxproAiGenerating();
        bridgeCommand(`maxpro:ai:generate:${JSON.stringify({ text: source })}`);
    }
</script>

<details class="ai" open>
    <summary>{tr.maxproAiTitle()}</summary>
    <p class="hint">{tr.maxproAiHint()}</p>
    <label class="form-label" for="maxpro-ai-source">{tr.maxproAiSource()}</label>
    <textarea
        id="maxpro-ai-source"
        class="form-control"
        rows="4"
        bind:value={source}
    ></textarea>
    <div class="buttons">
        <button
            class="btn btn-outline-secondary"
            on:click={() => bridgeCommand("maxpro:ai:pickfile")}
        >
            {tr.maxproAiPickFile()}
        </button>
        <button
            class="btn btn-outline-secondary"
            on:click={() => bridgeCommand("maxpro:ai:settings")}
        >
            {tr.maxproAiSettings()}
        </button>
        <button
            class="btn btn-primary"
            disabled={busy || !ready || source.trim() === ""}
            on:click={generate}
        >
            {busy ? tr.maxproAiGenerating() : tr.maxproAiGenerate()}
        </button>
    </div>
    {#if !ready && config}
        <p class="hint">{tr.maxproAiNotConfigured()}</p>
    {/if}
    {#if error}
        <p class="error">{error}</p>
    {:else if status}
        <p class="hint">{status}</p>
    {/if}
</details>

<style lang="scss">
    .ai {
        border: 1px solid var(--border-subtle, #ddd);
        border-radius: 6px;
        padding: 0.5em 0.8em;
        margin: 0.8em 0;
        summary {
            font-weight: bold;
            cursor: pointer;
        }
    }
    .buttons {
        display: flex;
        flex-wrap: wrap;
        gap: 0.5em;
        justify-content: flex-end;
        margin-top: 0.5em;
    }
    .hint {
        opacity: 0.75;
        font-size: 0.9em;
        margin: 0.4em 0;
    }
    .error {
        color: var(--accent-danger, #dc3545);
        margin: 0.4em 0;
    }
</style>
