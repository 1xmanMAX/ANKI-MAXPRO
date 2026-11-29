// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

/** Collection config key holding the last language used for lookups. */
export const PRONUNCIATION_LANG_CONFIG_KEY = "maxproPronunciationLang";
export const DEFAULT_PRONUNCIATION_LANG = "en";

/** Languages offered in the picker, as [ISO 639-1 code, endonym]. */
export const PRONUNCIATION_LANGUAGES: ReadonlyArray<readonly [string, string]> = [
    ["en", "English"],
    ["es", "Español"],
    ["fr", "Français"],
    ["de", "Deutsch"],
    ["it", "Italiano"],
    ["pt", "Português"],
    ["nl", "Nederlands"],
    ["ca", "Català"],
    ["pl", "Polski"],
    ["sv", "Svenska"],
    ["ru", "Русский"],
    ["uk", "Українська"],
    ["tr", "Türkçe"],
    ["ar", "العربية"],
    ["he", "עברית"],
    ["hi", "हिन्दी"],
    ["ja", "日本語"],
    ["ko", "한국어"],
    ["zh", "中文"],
];

const SOUND_TAG = /\[sound:[^\]]*\]/g;
const EDGE_PUNCTUATION = /^[\p{P}\p{S}\s]+|[\p{P}\p{S}\s]+$/gu;

/**
 * Pick the word to look up from a selection or a field's plain text: the first
 * non-empty line, without [sound:] tags or surrounding punctuation.
 */
export function guessLookupWord(text: string): string {
    const lines = text.replace(SOUND_TAG, " ").split(/\r?\n/);
    for (const line of lines) {
        const word = line.replace(EDGE_PUNCTUATION, "").replace(/\s+/g, " ");
        if (word) {
            return word;
        }
    }
    return "";
}

/** Validate the stored language, falling back to the default for bad values. */
export function normalizeStoredLanguage(value: unknown): string {
    if (typeof value === "string" && /^[a-z]{2,3}$/.test(value)) {
        return value;
    }
    return DEFAULT_PRONUNCIATION_LANG;
}

export interface PronunciationLike {
    url: string;
    mp3Url: string;
    author: string;
    license: string;
}

/** MP3 plays everywhere (including iOS), so prefer it when Commons has one. */
export function downloadUrl(audio: PronunciationLike): string {
    return audio.mp3Url || audio.url;
}

/** "Author · Licence", skipping whichever is unknown. */
export function creditLine(audio: PronunciationLike): string {
    return [audio.author, audio.license].filter(Boolean).join(" · ");
}
