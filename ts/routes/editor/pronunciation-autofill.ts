// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

/* Per-notetype pronunciation settings, and filling a note's audio field
 * automatically once its word field has been typed in. The same settings are
 * read by the desktop reviewer (to pick the native recording) and by the
 * browser's bulk "Add Pronunciations" action. */

import { guessLookupWord } from "./editor-toolbar/pronunciation";

export interface PronunciationSettings {
    /** Field holding the word to look up */
    wordField: string;
    /** Field the recording goes into */
    audioField: string;
    /** ISO 639-1 code */
    lang: string;
    /** Fill the audio field automatically after editing the word field */
    autoFill: boolean;
}

export function pronunciationSettingsKey(notetypeId: string | number | bigint): string {
    return `maxproPronunciation_${notetypeId}`;
}

/** Validate settings loaded from the collection config; null if unusable. */
export function parsePronunciationSettings(value: unknown): PronunciationSettings | null {
    if (!value || typeof value !== "object") {
        return null;
    }
    const v = value as Record<string, unknown>;
    if (
        typeof v.wordField !== "string"
        || typeof v.audioField !== "string"
        || typeof v.lang !== "string"
        || !/^[a-z]{2,3}$/.test(v.lang)
        || !v.wordField
        || !v.audioField
        || v.wordField === v.audioField
    ) {
        return null;
    }
    return {
        wordField: v.wordField,
        audioField: v.audioField,
        lang: v.lang,
        autoFill: v.autoFill === true,
    };
}

/** Guess sensible defaults: first field for the word, an "audio"-like field. */
export function defaultPronunciationSettings(
    fieldNames: string[],
    lang: string,
): PronunciationSettings | null {
    if (fieldNames.length < 2) {
        return null;
    }
    const audio = fieldNames.find((name, index) => index > 0 && /audio|sound|sonido|pronunc|voice|voz/i.test(name))
        ?? fieldNames[fieldNames.length - 1];
    return { wordField: fieldNames[0], audioField: audio, lang, autoFill: false };
}

const SOUND_TAG = /\[sound:[^\]]+\]/;

export function hasSoundTag(html: string): boolean {
    return SOUND_TAG.test(html);
}

/** Plain text of a field's HTML, keeping line breaks. */
export function fieldText(html: string): string {
    const withBreaks = html.replace(/<br\s*\/?>|<\/?(div|p|li)\b[^>]*>/gi, "\n");
    // A parsed document is inert, so images in the field aren't fetched.
    const doc = new DOMParser().parseFromString(withBreaks, "text/html");
    return doc.body.textContent ?? "";
}

export interface AutofillDeps {
    settings: PronunciationSettings | null;
    fieldNames: string[];
    getField(index: number): string;
    /** Add HTML to the end of a field. */
    appendToField(index: number, html: string): void | Promise<void>;
    /** Returns the media filename of the best recording, or null if none. */
    findRecording(word: string, lang: string): Promise<string | null>;
    /** False once the user has moved on to another note. */
    stillCurrent(): boolean;
}

export type AutofillResult = "filled" | "skipped" | "not-found";

/**
 * Called when a field loses focus. Fills the audio field if this was the word
 * field, auto-fill is on, and the audio field has no recording yet.
 */
export async function autofillAfterBlur(
    blurredIndex: number,
    deps: AutofillDeps,
): Promise<AutofillResult> {
    const { settings, fieldNames } = deps;
    if (!settings?.autoFill) {
        return "skipped";
    }
    const wordIndex = fieldNames.indexOf(settings.wordField);
    const audioIndex = fieldNames.indexOf(settings.audioField);
    if (blurredIndex !== wordIndex || audioIndex === -1) {
        return "skipped";
    }
    if (hasSoundTag(deps.getField(audioIndex))) {
        return "skipped";
    }
    const word = guessLookupWord(fieldText(deps.getField(wordIndex)));
    if (!word) {
        return "skipped";
    }
    const filename = await deps.findRecording(word, settings.lang);
    if (!filename) {
        return "not-found";
    }
    // Re-check: the user may have switched notes or added audio meanwhile.
    const current = deps.getField(audioIndex);
    if (!deps.stillCurrent() || hasSoundTag(current)) {
        return "skipped";
    }
    await deps.appendToField(audioIndex, `[sound:${filename}]`);
    return "filled";
}
