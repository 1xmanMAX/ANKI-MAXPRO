// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

import { expect, test } from "vitest";

import { aiReady, appendGenerated, toBridgeResult } from "./ai";

test("toBridgeResult fills missing fields", () => {
    expect(toBridgeResult(undefined)).toEqual({
        ok: false,
        text: "",
        error: "",
        name: "",
    });
    expect(toBridgeResult({ ok: true, text: "a :: b", name: 3 })).toEqual({
        ok: true,
        text: "a :: b",
        error: "",
        name: "",
    });
});

test("appendGenerated keeps existing text and skips empty results", () => {
    expect(appendGenerated("", " q :: a \n")).toBe("q :: a");
    expect(appendGenerated("x :: y\n\n", "q :: a")).toBe("x :: y\nq :: a");
    expect(appendGenerated("x :: y", "   ")).toBe("x :: y");
});

test("aiReady needs a key except for the mock and local servers", () => {
    expect(aiReady(null)).toBe(false);
    expect(aiReady({ provider: "anthropic", has_key: false, base_url: "" })).toBe(false);
    expect(aiReady({ provider: "anthropic", has_key: true, base_url: "" })).toBe(true);
    expect(aiReady({ provider: "mock", has_key: false, base_url: "" })).toBe(true);
    expect(
        aiReady({ provider: "openai", has_key: false, base_url: "http://localhost:11434/v1" }),
    ).toBe(true);
});
