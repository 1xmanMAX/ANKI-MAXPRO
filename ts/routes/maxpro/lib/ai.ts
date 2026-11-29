// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

// Anki MaxPro: AI card generation on the bulk add page. The request is made
// by the Qt side (qt/aqt/maxpro/ai.py), which answers through window
// callbacks; these helpers keep the page logic testable.

export interface BridgeResult {
    ok: boolean;
    text: string;
    error: string;
    name: string;
}

/** Normalise a value sent by Python, which may be missing fields. */
export function toBridgeResult(value: unknown): BridgeResult {
    const v = (value ?? {}) as Record<string, unknown>;
    const str = (x: unknown) => (typeof x === "string" ? x : "");
    return {
        ok: v.ok === true,
        text: str(v.text),
        error: str(v.error),
        name: str(v.name),
    };
}

/** Add generated cards after the text already in the box. */
export function appendGenerated(existing: string, generated: string): string {
    const cards = generated.trim();
    if (!cards) {
        return existing;
    }
    const base = existing.replace(/\s+$/, "");
    return base ? `${base}\n${cards}` : cards;
}

export interface AiPublicConfig {
    provider: string;
    has_key: boolean;
    base_url: string;
}

export function aiReady(config: AiPublicConfig | null): boolean {
    if (!config) {
        return false;
    }
    return (
        config.provider === "mock"
        || config.has_key
        || (config.provider === "openai" && !!config.base_url)
    );
}
