<!--
Copyright: Anki Software, LLC and contributors
License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html
-->
<!-- Anki MaxPro: calibration curve (actual accuracy vs stated confidence),
     shown on the statistics screen. -->
<script lang="ts">
    import type { MaxproCalibrationResponse } from "@generated/anki/maxpro_pb";
    import type { GraphsResponse } from "@generated/anki/stats_pb";
    import { maxproCalibration } from "@generated/backend";
    import * as tr from "@generated/ftl";
    import { getContext } from "svelte";
    import type { Writable } from "svelte/store";
    import { readable } from "svelte/store";

    import Graph from "../../graphs/Graph.svelte";
    import { calibrationPoints, verdict } from "../lib/calibration";

    export let sourceData: GraphsResponse | null = null;

    interface GraphsQuery {
        search: Writable<string>;
        days: Writable<number>;
    }
    // provided by GraphsPage; fall back to the whole collection
    const query: GraphsQuery | undefined = getContext("graphsQuery");
    const search = query?.search ?? readable("");
    const days = query?.days ?? readable(0);

    let data: MaxproCalibrationResponse | null = null;
    let requestId = 0;

    async function refresh(searchText: string, dayCount: number): Promise<void> {
        const id = ++requestId;
        const resp = await maxproCalibration(
            { search: searchText, days: dayCount },
            { alertOnError: false },
        );
        // ignore responses that arrive after a newer request
        if (id === requestId) {
            data = resp;
        }
    }

    // sourceData changes whenever the graphs reload (search, range or
    // collection changes), so refresh with it
    $: if (sourceData) {
        refresh($search, $days).catch(() => (data = null));
    }

    const width = 600;
    const height = 300;
    const margin = { left: 50, right: 20, top: 15, bottom: 42 };
    const plotWidth = width - margin.left - margin.right;
    const plotHeight = height - margin.top - margin.bottom;
    const ticks = [0, 25, 50, 75, 100];
    const x = (pct: number) => margin.left + (pct / 100) * plotWidth;
    const y = (pct: number) => margin.top + plotHeight - (pct / 100) * plotHeight;

    $: points = data ? calibrationPoints(data) : [];
    $: kind = data ? verdict(data) : "none";
    $: linePath = points
        .map((p, i) => `${i === 0 ? "M" : "L"}${x(p.confidence)},${y(p.accuracy)}`)
        .join(" ");

    const title = tr.maxproCalibrationTitle();
    const subtitle = tr.maxproCalibrationSubtitle();
</script>

<Graph {title} {subtitle}>
    <svg viewBox={`0 0 ${width} ${height}`} role="img" aria-label={title}>
        {#each ticks as tick}
            <line class="grid" x1={x(0)} x2={x(100)} y1={y(tick)} y2={y(tick)} />
            <text class="tick" x={margin.left - 8} y={y(tick) + 4} text-anchor="end">
                {tick}%
            </text>
            <text
                class="tick"
                x={x(tick)}
                y={height - margin.bottom + 16}
                text-anchor="middle"
            >
                {tick}%
            </text>
        {/each}
        <line class="ideal" x1={x(0)} y1={y(0)} x2={x(100)} y2={y(100)} />
        <text
            class="axis"
            x={margin.left + plotWidth / 2}
            y={height - 6}
            text-anchor="middle"
        >
            {tr.maxproCalibrationConfidenceAxis()}
        </text>
        <text
            class="axis"
            text-anchor="middle"
            transform={`translate(12, ${margin.top + plotHeight / 2}) rotate(-90)`}
        >
            {tr.maxproCalibrationAccuracyAxis()}
        </text>
        {#if points.length > 1}
            <path class="curve" d={linePath} />
        {/if}
        {#each points as point}
            <circle
                class="point"
                cx={x(point.confidence)}
                cy={y(point.accuracy)}
                r={point.radius}
            >
                <title>
                    {tr.maxproCalibrationPoint({
                        confidence: String(point.confidence),
                        correct: point.correct,
                        total: point.total,
                        accuracy: String(Math.round(point.accuracy)),
                    })}
                </title>
            </circle>
        {/each}
        {#if kind === "none"}
            <rect
                class="no-data"
                x={x(0)}
                y={y(100)}
                width={plotWidth}
                height={plotHeight}
            />
            <foreignObject
                x={x(10)}
                y={y(65)}
                width={plotWidth * 0.8}
                height={plotHeight * 0.4}
            >
                <div class="no-data-text">{tr.maxproCalibrationNoData()}</div>
            </foreignObject>
        {/if}
    </svg>
    {#if data && kind !== "none"}
        <div class="summary">
            <div>{tr.maxproCalibrationAnswers({ count: data.total })}</div>
            <div>
                {#if kind === "overconfident"}
                    {tr.maxproCalibrationOverconfident({
                        points: String(Math.round(data.overconfidence)),
                    })}
                {:else if kind === "underconfident"}
                    {tr.maxproCalibrationUnderconfident({
                        points: String(Math.round(-data.overconfidence)),
                    })}
                {:else}
                    {tr.maxproCalibrationWellCalibrated()}
                {/if}
            </div>
            <div>
                {tr.maxproCalibrationBrier({ score: data.brierScore.toFixed(3) })}
            </div>
        </div>
    {/if}
</Graph>

<style lang="scss">
    .grid {
        stroke: currentColor;
        opacity: 0.1;
    }
    .tick {
        fill: currentColor;
        opacity: 0.5;
        font-size: 10px;
    }
    .axis {
        fill: currentColor;
        opacity: 0.7;
        font-size: 11px;
    }
    .ideal {
        stroke: currentColor;
        opacity: 0.35;
        stroke-dasharray: 4 4;
    }
    .curve {
        fill: none;
        stroke: var(--state-review, #3b82f6);
        stroke-width: 2;
    }
    .point {
        fill: var(--state-review, #3b82f6);
        fill-opacity: 0.75;
        stroke: var(--canvas, white);
        stroke-width: 1;
    }
    .no-data {
        fill: var(--canvas-elevated);
        opacity: 0.85;
    }
    .no-data-text {
        text-align: center;
        color: grey;
        font-size: 13px;
    }
    .summary {
        text-align: center;
        margin-top: 0.5em;
        line-height: 1.5;
    }
</style>
