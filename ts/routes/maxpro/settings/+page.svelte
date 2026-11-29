<!--
Copyright: Anki Software, LLC and contributors
License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html
-->
<!-- Anki MaxPro: settings for the fork's study features. -->
<script lang="ts">
    import "../maxpro-base.scss";

    import { maxproSetSettings } from "@generated/backend";
    import * as tr from "@generated/ftl";

    import type { PageData } from "./$types";

    export let data: PageData;

    let settings = data.settings;
    let status = "";

    async function save(): Promise<void> {
        await maxproSetSettings(settings);
        status = tr.maxproSettingsSaved();
    }

    // any edit clears the "saved" message
    $: (settings, (status = ""));
</script>

<div class="maxpro-settings">
    <h1>{tr.maxproSettingsTitle()}</h1>

    <section>
        <h2>{tr.maxproSettingsConfidence()}</h2>
        <label class="form-check">
            <input
                class="form-check-input"
                type="checkbox"
                bind:checked={settings.confidenceEnabled}
            />
            {tr.maxproSettingsConfidenceEnabled()}
        </label>
    </section>

    <section>
        <h2>{tr.maxproSettingsWhy()}</h2>
        <label class="form-check">
            <input
                class="form-check-input"
                type="checkbox"
                bind:checked={settings.whyEnabled}
            />
            {tr.maxproSettingsWhyEnabled()}
        </label>
        <label class="field">
            {tr.maxproSettingsWhyField()}
            <input
                class="form-control"
                type="text"
                bind:value={settings.whyFieldName}
            />
        </label>
        <p class="hint">{tr.maxproSettingsWhyFieldHint()}</p>
    </section>

    <section>
        <h2>{tr.maxproSettingsBreaks()}</h2>
        <label class="form-check">
            <input
                class="form-check-input"
                type="checkbox"
                bind:checked={settings.breakReminderEnabled}
            />
            {tr.maxproSettingsBreakEnabled()}
        </label>
        <label class="field">
            {tr.maxproSettingsBreakInterval()}
            <input
                class="form-control"
                type="number"
                min="5"
                max="240"
                bind:value={settings.breakIntervalMinutes}
            />
        </label>
        <label class="field">
            {tr.maxproSettingsBreakLength()}
            <input
                class="form-control"
                type="number"
                min="1"
                max="60"
                bind:value={settings.breakLengthMinutes}
            />
        </label>
        <label class="form-check">
            <input
                class="form-check-input"
                type="checkbox"
                bind:checked={settings.fatigueWarningEnabled}
            />
            {tr.maxproSettingsFatigueEnabled()}
        </label>
        <label class="field">
            {tr.maxproSettingsFatigueWindow()}
            <input
                class="form-control"
                type="number"
                min="5"
                max="200"
                bind:value={settings.fatigueWindow}
            />
        </label>
        <label class="field">
            {tr.maxproSettingsFatigueDrop()}
            <input
                class="form-control"
                type="number"
                min="5"
                max="90"
                bind:value={settings.fatigueDropPercent}
            />
        </label>
    </section>

    <section>
        <h2>{tr.maxproSettingsSuggestion()}</h2>
        <label class="form-check">
            <input
                class="form-check-input"
                type="checkbox"
                bind:checked={settings.answerSuggestionEnabled}
            />
            {tr.maxproSettingsSuggestionEnabled()}
        </label>
    </section>

    <section>
        <h2>{tr.maxproSettingsGoal()}</h2>
        <label class="form-check">
            <input
                class="form-check-input"
                type="checkbox"
                bind:checked={settings.goalEnabled}
            />
            {tr.maxproSettingsGoalEnabled()}
        </label>
        <label class="field">
            {tr.maxproSettingsGoalAnswers()}
            <input
                class="form-control"
                type="number"
                min="1"
                max="2000"
                bind:value={settings.dailyGoalAnswers}
            />
        </label>
        <label class="field">
            {tr.maxproSettingsGoalGrace()}
            <input
                class="form-control"
                type="number"
                min="0"
                max="3"
                bind:value={settings.graceDaysPerWeek}
            />
        </label>
    </section>

    <section>
        <h2>{tr.maxproExamTitle()}</h2>
        <label class="field">
            {tr.maxproSettingsExamMaxRetention()}
            <input
                class="form-control"
                type="number"
                min="80"
                max="99"
                bind:value={settings.examMaxRetentionPercent}
            />
        </label>
    </section>

    <section>
        <h2>{tr.maxproSettingsSync()}</h2>
        <label class="form-check">
            <input
                class="form-check-input"
                type="checkbox"
                bind:checked={settings.syncEnabled}
            />
            {tr.maxproSettingsSyncEnabled()}
        </label>
        <p class="hint">{tr.maxproSettingsSyncHint()}</p>
    </section>

    <p class="hint">
        {tr.maxproSettingsLocalDataV2({ file: "collection.maxpro.sqlite" })}
    </p>

    <div class="footer">
        <span class="status">{status}</span>
        <button class="btn btn-primary" on:click={save}>
            {tr.maxproSettingsSave()}
        </button>
    </div>
</div>

<style lang="scss">
    .maxpro-settings {
        max-width: 40em;
        margin: 0 auto;
    }
    h1 {
        font-size: 1.4em;
        margin-top: 0.8em;
    }
    h2 {
        font-size: 1.1em;
        margin-top: 1.2em;
    }
    .field {
        display: block;
        margin: 0.5em 0;
        input {
            max-width: 20em;
        }
    }
    .hint {
        opacity: 0.75;
        font-size: 0.9em;
    }
    .footer {
        display: flex;
        justify-content: flex-end;
        align-items: center;
        gap: 1em;
        margin-top: 1em;
    }
</style>
