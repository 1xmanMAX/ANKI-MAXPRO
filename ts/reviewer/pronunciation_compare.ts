// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

import { bridgeCommand } from "@tslib/bridgecommand";

/* Side-by-side waveforms of a card's native recording and the user's own
 * voice, shown by the desktop reviewer's "Speak and compare" action. */

export interface Waveform {
    /** Peak per bucket, 0..1 */
    peaks: number[];
    /** Seconds */
    duration: number;
}

export interface ComparisonData {
    /** Media filename of the native recording, or null when the reference is a
     * text-to-speech voice (which has no file to draw) */
    native: string | null;
    /** Computed from the WAV in Python, or null if it couldn't be read */
    user: Waveform | null;
    labels: {
        native: string;
        user: string;
        replay: string;
        close: string;
        /** Contains a literal "{ratio}" placeholder */
        speed: string;
    };
}

const PANEL_ID = "maxpro-pronunciation-compare";
const BUCKETS = 160;
/** Buckets quieter than this (relative to the loudest) count as silence. */
export const SILENCE_THRESHOLD = 0.08;

/** Reduce raw samples to `buckets` peaks, scaled so the loudest is 1. */
export function computePeaks(samples: ArrayLike<number>, buckets = BUCKETS): number[] {
    const count = Math.min(buckets, samples.length);
    const peaks: number[] = [];
    for (let i = 0; i < count; i++) {
        const start = Math.floor((i * samples.length) / count);
        const end = Math.floor(((i + 1) * samples.length) / count);
        let peak = 0;
        for (let j = start; j < end; j++) {
            const value = Math.abs(samples[j]);
            if (value > peak) {
                peak = value;
            }
        }
        peaks.push(peak);
    }
    const loudest = Math.max(0, ...peaks);
    return loudest > 0 ? peaks.map((p) => p / loudest) : peaks;
}

/**
 * Drop leading and trailing silence, so that a pause before the user starts
 * speaking doesn't skew the comparison. The duration shrinks to match.
 */
export function trimSilence(wave: Waveform, threshold = SILENCE_THRESHOLD): Waveform {
    const { peaks } = wave;
    const first = peaks.findIndex((p) => p >= threshold);
    if (first === -1) {
        return wave;
    }
    let last = peaks.length - 1;
    while (peaks[last] < threshold) {
        last--;
    }
    const kept = peaks.slice(first, last + 1);
    return { peaks: kept, duration: (wave.duration * kept.length) / peaks.length };
}

/** How long the user took relative to the native speaker, eg "1.3". */
export function speedRatio(native: Waveform, user: Waveform): string | null {
    if (native.duration <= 0 || user.duration <= 0) {
        return null;
    }
    return (user.duration / native.duration).toFixed(1);
}

async function nativeWaveform(filename: string): Promise<Waveform | null> {
    try {
        const response = await fetch(encodeURIComponent(filename));
        if (!response.ok) {
            return null;
        }
        const context = new AudioContext();
        try {
            const buffer = await context.decodeAudioData(await response.arrayBuffer());
            return { peaks: computePeaks(buffer.getChannelData(0)), duration: buffer.duration };
        } finally {
            context.close();
        }
    } catch {
        return null;
    }
}

function drawWaveform(canvas: HTMLCanvasElement, wave: Waveform | null, color: string): void {
    const scale = window.devicePixelRatio || 1;
    const width = canvas.clientWidth * scale;
    const height = canvas.clientHeight * scale;
    canvas.width = width;
    canvas.height = height;
    const ctx = canvas.getContext("2d");
    if (!ctx || !wave?.peaks.length) {
        return;
    }
    ctx.fillStyle = color;
    const barWidth = width / wave.peaks.length;
    wave.peaks.forEach((peak, i) => {
        const barHeight = Math.max(scale, peak * height * 0.9);
        ctx.fillRect(i * barWidth, (height - barHeight) / 2, Math.max(scale, barWidth - scale), barHeight);
    });
}

function button(label: string, onClick: () => void): HTMLButtonElement {
    const el = document.createElement("button");
    el.textContent = label;
    el.addEventListener("click", onClick);
    return el;
}

function row(label: string, cmd: string): [HTMLDivElement, HTMLCanvasElement] {
    const container = document.createElement("div");
    container.className = "maxpro-wave-row";
    const play = button(`▶ ${label}`, () => bridgeCommand(`compare:${cmd}`));
    const canvas = document.createElement("canvas");
    container.append(play, canvas);
    return [container, canvas];
}

function ensureStyles(): void {
    if (document.getElementById(`${PANEL_ID}-style`)) {
        return;
    }
    const style = document.createElement("style");
    style.id = `${PANEL_ID}-style`;
    style.textContent = `
#${PANEL_ID} {
    position: fixed; left: 50%; bottom: 1rem; transform: translateX(-50%);
    width: min(40rem, calc(100vw - 2rem)); box-sizing: border-box;
    padding: 0.75rem; border-radius: 0.5rem; z-index: 1000;
    background: var(--canvas-elevated, #fff); color: var(--fg, #000);
    border: 1px solid var(--border, #ccc); box-shadow: 0 0.25rem 1rem rgba(0,0,0,0.2);
    font-size: 0.9rem; text-align: left;
}
#${PANEL_ID} .maxpro-wave-row { display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.5rem; }
#${PANEL_ID} .maxpro-wave-row button { flex: 0 0 6.5rem; text-align: left; }
#${PANEL_ID} canvas { flex: 1 1 auto; min-width: 0; height: 3rem; }
#${PANEL_ID} .maxpro-footer { display: flex; align-items: center; gap: 0.5rem; }
#${PANEL_ID} .maxpro-speed { flex: 1 1 auto; color: var(--fg-subtle, #666); }
`;
    document.head.append(style);
}

export function _hidePronunciationComparison(): void {
    document.getElementById(PANEL_ID)?.remove();
}

export async function _showPronunciationComparison(data: ComparisonData): Promise<void> {
    _hidePronunciationComparison();
    ensureStyles();

    const panel = document.createElement("div");
    panel.id = PANEL_ID;
    const [nativeRow, nativeCanvas] = row(data.labels.native, "native");
    const [userRow, userCanvas] = row(data.labels.user, "user");
    const footer = document.createElement("div");
    footer.className = "maxpro-footer";
    const speed = document.createElement("span");
    speed.className = "maxpro-speed";
    footer.append(
        speed,
        button(data.labels.replay, () => bridgeCommand("compare:replay")),
        button(data.labels.close, _hidePronunciationComparison),
    );
    panel.append(nativeRow, userRow, footer);
    document.body.append(panel);

    const styles = getComputedStyle(document.documentElement);
    const nativeColor = styles.getPropertyValue("--accent-card").trim() || "#3b82f6";
    const userColor = styles.getPropertyValue("--state-learn").trim() || "#f97316";

    const user = data.user ? trimSilence(data.user) : null;
    drawWaveform(userCanvas, user, userColor);

    const decoded = data.native ? await nativeWaveform(data.native) : null;
    // The user may have closed the panel or moved on while decoding.
    if (!panel.isConnected) {
        return;
    }
    const native = decoded ? trimSilence(decoded) : null;
    drawWaveform(nativeCanvas, native, nativeColor);
    const ratio = native && user ? speedRatio(native, user) : null;
    if (ratio) {
        speed.textContent = data.labels.speed.replace("{ratio}", ratio);
    }
}
