<!--
Copyright: Anki Software, LLC and contributors
License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html
-->
<!-- Anki MaxPro: exam mode, with a forecast per exam. -->
<script lang="ts">
    import "../maxpro-base.scss";

    import { maxproExamPlans, maxproSetExamTarget } from "@generated/backend";
    import * as tr from "@generated/ftl";
    import { bridgeCommand } from "@tslib/bridgecommand";

    import { forecastBars, isoDate } from "../lib/exam";
    import type { PageData } from "./$types";

    export let data: PageData;

    let plans = data.plans;
    let deckId: bigint = data.decks[0]?.id ?? 1n;
    let date = isoDate(new Date(), 30);
    let busy = false;

    async function refresh(): Promise<void> {
        plans = (await maxproExamPlans({})).plans;
    }

    async function setTarget(id: bigint, value: string): Promise<void> {
        busy = true;
        try {
            await maxproSetExamTarget({ deckId: id, date: value });
            await refresh();
        } finally {
            busy = false;
        }
    }
</script>

<div class="exam">
    <h1>{tr.maxproExamTitle()}</h1>
    <p class="hint">{tr.maxproExamHint()}</p>

    <form class="add" on:submit|preventDefault={() => setTarget(deckId, date)}>
        <label>
            {tr.maxproExamDeck()}
            <select class="form-select" bind:value={deckId}>
                {#each data.decks as deck}
                    <option value={deck.id}>{deck.name}</option>
                {/each}
            </select>
        </label>
        <label>
            {tr.maxproExamDate()}
            <input
                class="form-control"
                type="date"
                min={isoDate(new Date())}
                bind:value={date}
            />
        </label>
        <button class="btn btn-primary" type="submit" disabled={busy || !date}>
            {tr.maxproExamSet()}
        </button>
    </form>

    {#if plans.length === 0}
        <p class="empty">{tr.maxproExamNone()}</p>
    {/if}

    {#each plans as plan (plan.deckId)}
        <section class="plan">
            <header>
                <h2>{plan.deckName}</h2>
                <span class="when">
                    {plan.date} · {tr.maxproExamDaysLeft({ days: plan.daysLeft })}
                </span>
                <button
                    class="btn btn-sm btn-outline-secondary"
                    disabled={busy}
                    on:click={() => setTarget(plan.deckId, "")}
                >
                    {tr.maxproExamRemove()}
                </button>
            </header>
            {#if !plan.fsrsEnabled}
                <p class="warn">{tr.maxproExamFsrsOff()}</p>
            {/if}
            <ul class="facts">
                <li>
                    {tr.maxproExamRetention({
                        planned: String(plan.plannedRetentionPercent),
                        base: String(plan.baseRetentionPercent),
                    })}
                </li>
                <li>
                    {tr.maxproExamNew({
                        new: String(plan.newCards),
                        total: plan.totalCards,
                    })}
                </li>
                <li>
                    {tr.maxproExamNewPerDay({
                        needed: String(plan.newPerDayNeeded),
                        preset: String(plan.presetNewPerDay),
                    })}
                </li>
                {#if plan.predictedRecallPercent > 0}
                    <li>
                        {tr.maxproExamRecall({
                            percent: String(Math.round(plan.predictedRecallPercent)),
                        })}
                    </li>
                    <li>
                        {tr.maxproExamWeak({ count: plan.weakCards })}
                        {#if plan.weakCards > 0}
                            <button
                                class="btn btn-sm btn-outline-primary"
                                on:click={() =>
                                    bridgeCommand(`maxpro:weakdeck:${plan.deckId}`)}
                            >
                                {tr.maxproExamWeakDeck()}
                            </button>
                        {/if}
                    </li>
                {/if}
            </ul>
            <h3>{tr.maxproExamForecast()}</h3>
            <div class="chart" role="img" aria-label={tr.maxproExamForecast()}>
                {#each forecastBars(plan.forecast) as bar}
                    <div class="col" title={`+${bar.day}: ${bar.total}`}>
                        <span class="new" style:height="{bar.newCards}%"></span>
                        <span class="rev" style:height="{bar.reviews}%"></span>
                    </div>
                {/each}
            </div>
            <div class="legend">
                <span class="swatch rev"></span>
                {tr.maxproExamForecastReviews()}
                <span class="swatch new"></span>
                {tr.maxproExamForecastNew()}
            </div>
        </section>
    {/each}
</div>

<style lang="scss">
    .exam {
        max-width: 60em;
        margin: 0 auto;
    }
    h1 {
        font-size: 1.4em;
        margin-top: 0.8em;
    }
    h2 {
        font-size: 1.15em;
        margin: 0;
    }
    h3 {
        font-size: 1em;
        margin-top: 0.8em;
    }
    .hint,
    .empty,
    .when {
        opacity: 0.8;
    }
    .warn {
        color: var(--accent-danger, #dc3545);
    }
    .add {
        display: flex;
        flex-wrap: wrap;
        gap: 0.75em;
        align-items: flex-end;
        margin: 1em 0;
    }
    .plan {
        border: 1px solid var(--border-subtle, #ddd);
        border-radius: 6px;
        padding: 0.8em 1em;
        margin: 1em 0;
        header {
            display: flex;
            gap: 0.8em;
            align-items: baseline;
            flex-wrap: wrap;
        }
    }
    .chart {
        display: flex;
        align-items: flex-end;
        gap: 1px;
        height: 120px;
        border-bottom: 1px solid var(--border-subtle, #ccc);
        .col {
            flex: 1;
            height: 100%;
            display: flex;
            flex-direction: column-reverse;
        }
    }
    .rev {
        background: var(--state-review, #16a34a);
    }
    .new {
        background: var(--state-new, #3b82f6);
    }
    .legend {
        font-size: 0.85em;
        opacity: 0.8;
        margin-top: 0.3em;
    }
    .swatch {
        display: inline-block;
        width: 0.8em;
        height: 0.8em;
        margin: 0 0.3em 0 0.8em;
        vertical-align: middle;
    }
</style>
