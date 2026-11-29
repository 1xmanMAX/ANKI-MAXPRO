// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

import { describe, expect, test } from "vitest";

import {
    creditLine,
    DEFAULT_PRONUNCIATION_LANG,
    downloadUrl,
    guessLookupWord,
    normalizeStoredLanguage,
} from "./pronunciation";

describe("guessLookupWord", () => {
    test.each([
        ["hola", "hola"],
        ["  ¡Hola!  ", "Hola"],
        ["«bonjour»,", "bonjour"],
        ["hello [sound:En-us-hello.mp3]", "hello"],
        ["[sound:x.mp3]\n\n  good morning  \nsecond line", "good morning"],
        ["New   York", "New York"],
        ["l'eau", "l'eau"],
        ["café-crème", "café-crème"],
    ])("%j is looked up as %j", (text, expected) => {
        expect(guessLookupWord(text)).toBe(expected);
    });

    test("text with no letters gives an empty word", () => {
        expect(guessLookupWord(" ... [sound:a.mp3] !? ")).toBe("");
    });
});

describe("normalizeStoredLanguage", () => {
    test("keeps a saved language code", () => {
        expect(normalizeStoredLanguage("fr")).toBe("fr");
    });

    test.each([
        ["missing", null],
        ["empty", ""],
        ["not a code", "<script>"],
        ["wrong type", 42],
    ])("falls back to the default when %s", (_label, value) => {
        expect(normalizeStoredLanguage(value)).toBe(DEFAULT_PRONUNCIATION_LANG);
    });
});

describe("recording helpers", () => {
    const audio = {
        url: "https://upload.wikimedia.org/a/ab/Es-hola.ogg",
        mp3Url: "https://upload.wikimedia.org/transcoded/a/ab/Es-hola.ogg/Es-hola.ogg.mp3",
        author: "Some User",
        license: "CC BY-SA 3.0",
    };

    test("downloads the MP3 transcode when there is one", () => {
        expect(downloadUrl(audio)).toBe(audio.mp3Url);
        expect(downloadUrl({ ...audio, mp3Url: "" })).toBe(audio.url);
    });

    test("credit line omits unknown parts", () => {
        expect(creditLine(audio)).toBe("Some User · CC BY-SA 3.0");
        expect(creditLine({ ...audio, author: "" })).toBe("CC BY-SA 3.0");
        expect(creditLine({ ...audio, author: "", license: "" })).toBe("");
    });
});
