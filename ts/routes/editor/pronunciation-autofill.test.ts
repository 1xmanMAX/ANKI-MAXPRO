// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html
// @vitest-environment jsdom

import { describe, expect, test, vi } from "vitest";

import {
    autofillAfterBlur,
    type AutofillDeps,
    defaultPronunciationSettings,
    fieldText,
    parsePronunciationSettings,
    type PronunciationSettings,
} from "./pronunciation-autofill";

const SETTINGS: PronunciationSettings = {
    wordField: "Front",
    audioField: "Audio",
    lang: "es",
    autoFill: true,
};

function makeDeps(fields: string[], overrides: Partial<AutofillDeps> = {}) {
    const values = [...fields];
    const deps: AutofillDeps = {
        settings: SETTINGS,
        fieldNames: ["Front", "Back", "Audio"],
        getField: (i) => values[i],
        appendToField: (i, html) => {
            values[i] += html;
        },
        findRecording: vi.fn(async () => "Es-hola.mp3"),
        stillCurrent: () => true,
        ...overrides,
    };
    return { deps, values };
}

describe("autofillAfterBlur", () => {
    test("leaving the word field fills an empty audio field", async () => {
        const { deps, values } = makeDeps(["¡Hola!", "hello", ""]);

        expect(await autofillAfterBlur(0, deps)).toBe("filled");

        expect(deps.findRecording).toHaveBeenCalledWith("Hola", "es");
        expect(values[2]).toBe("[sound:Es-hola.mp3]");
    });

    test("keeps existing non-audio content in the audio field", async () => {
        const { deps, values } = makeDeps(["hola", "", "note: "]);

        await autofillAfterBlur(0, deps);

        expect(values[2]).toBe("note: [sound:Es-hola.mp3]");
    });

    test.each([
        ["another field was left", 1, ["hola", "", ""], SETTINGS],
        ["auto-fill is off", 0, ["hola", "", ""], { ...SETTINGS, autoFill: false }],
        ["the audio field already has a recording", 0, ["hola", "", "[sound:mine.mp3]"], SETTINGS],
        ["the word field is empty", 0, ["<br>", "", ""], SETTINGS],
        ["the audio field no longer exists", 0, ["hola", "", ""], { ...SETTINGS, audioField: "Gone" }],
    ])("does nothing when %s", async (_label, index, fields, settings) => {
        const { deps, values } = makeDeps(fields, { settings });

        expect(await autofillAfterBlur(index, deps)).toBe("skipped");

        expect(deps.findRecording).not.toHaveBeenCalled();
        expect(values).toEqual(fields);
    });

    test("reports when no recording exists", async () => {
        const { deps, values } = makeDeps(["xyzzy", "", ""], {
            findRecording: vi.fn(async () => null),
        });

        expect(await autofillAfterBlur(0, deps)).toBe("not-found");
        expect(values[2]).toBe("");
    });

    test("doesn't write into a note the user has moved away from", async () => {
        const { deps, values } = makeDeps(["hola", "", ""], { stillCurrent: () => false });

        expect(await autofillAfterBlur(0, deps)).toBe("skipped");
        expect(values[2]).toBe("");
    });
});

describe("parsePronunciationSettings", () => {
    test("accepts valid settings, treating a missing autoFill as off", () => {
        expect(parsePronunciationSettings({ wordField: "Front", audioField: "Audio", lang: "fr" }))
            .toEqual({ wordField: "Front", audioField: "Audio", lang: "fr", autoFill: false });
    });

    test.each([
        ["null", null],
        ["a string", "Front"],
        ["a missing field", { wordField: "Front", lang: "fr" }],
        ["the same field twice", { wordField: "Front", audioField: "Front", lang: "fr" }],
        ["a bad language", { wordField: "Front", audioField: "Audio", lang: "French" }],
    ])("rejects %s", (_label, value) => {
        expect(parsePronunciationSettings(value)).toBeNull();
    });
});

describe("defaultPronunciationSettings", () => {
    test("uses the first field for the word and an audio-looking field for the recording", () => {
        expect(defaultPronunciationSettings(["Palabra", "Significado", "Sonido", "Notas"], "es"))
            .toEqual({ wordField: "Palabra", audioField: "Sonido", lang: "es", autoFill: false });
    });

    test("falls back to the last field", () => {
        expect(defaultPronunciationSettings(["Front", "Back"], "en")?.audioField).toBe("Back");
    });

    test("is unavailable for single-field note types", () => {
        expect(defaultPronunciationSettings(["Text"], "en")).toBeNull();
    });
});

describe("fieldText", () => {
    test("turns HTML line breaks into newlines and drops tags", () => {
        expect(fieldText("<b>uno</b><br>dos<div>tres</div>")).toBe("uno\ndos\ntres\n");
        expect(fieldText("a &amp; b")).toBe("a & b");
    });
});
