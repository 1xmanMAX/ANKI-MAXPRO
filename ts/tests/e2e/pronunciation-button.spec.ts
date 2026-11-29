// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

/**
 * Editor toolbar Pronunciation button (PronunciationButton.svelte).
 *
 * Network lookups are mocked so the test doesn't depend on Wikimedia.
 */

import {
    AddMediaFromUrlRequest,
    AddMediaFromUrlResponse,
    FetchPronunciationsRequest,
    FetchPronunciationsResponse,
    Pronunciation,
} from "@generated/anki/media_pb";

import { expect, test } from "./fixtures";
import { decodeRequestBody, editableField, isRpc } from "./helpers";

const RECORDING = new Pronunciation({
    url: "https://upload.wikimedia.org/wikipedia/commons/a/a2/Es-hola.oga",
    mp3Url: "https://upload.wikimedia.org/wikipedia/commons/transcoded/a/a2/Es-hola.oga/Es-hola.oga.mp3",
    sourceFile: "Es-hola.oga",
    source: "wiktionary",
    license: "CC BY-SA 3.0",
    author: "Josemoya",
    pageUrl: "https://commons.wikimedia.org/wiki/File:Es-hola.oga",
});

test("pronunciation button looks up the field's word and inserts the chosen recording", async ({ editor: page }) => {
    await page.route("**/_anki/fetchPronunciations", (route) =>
        route.fulfill({
            contentType: "application/binary",
            body: Buffer.from(
                new FetchPronunciationsResponse({ audio: [RECORDING], ipa: ["/ˈola/"] }).toBinary(),
            ),
        }));
    await page.route("**/_anki/addMediaFromUrl", (route) =>
        route.fulfill({
            contentType: "application/binary",
            body: Buffer.from(new AddMediaFromUrlResponse({ filename: "Es-hola.mp3" }).toBinary()),
        }));

    const field = editableField(page, 0);
    await field.click();
    await page.keyboard.type("¡hola!");

    const searchReq = page.waitForRequest(isRpc("fetchPronunciations"), { timeout: 10_000 });
    await page.locator("button[title^=\"Find native pronunciation\"]").click();

    const query = decodeRequestBody(await searchReq, FetchPronunciationsRequest);
    expect(query.word).toBe("hola");
    expect(query.lang).toBe("en");

    const panel = page.locator(".pronunciation");
    await expect(panel.getByText("Es-hola.oga")).toBeVisible();
    await expect(panel.getByText("Josemoya · CC BY-SA 3.0")).toBeVisible();
    await expect(panel.getByRole("button", { name: "/ˈola/" })).toBeVisible();
    await page.screenshot({ path: test.info().outputPath("pronunciation-panel.png") });

    const addMediaReq = page.waitForRequest(isRpc("addMediaFromUrl"), { timeout: 10_000 });
    await panel.getByRole("button", { name: "Insert" }).click();

    expect(decodeRequestBody(await addMediaReq, AddMediaFromUrlRequest).url).toBe(RECORDING.mp3Url);
    await expect(field).toContainText("¡hola![sound:Es-hola.mp3]", { timeout: 5_000 });
});

test("with auto-fill on, leaving the word field fills the audio field", async ({ editor: page }) => {
    const lookups: FetchPronunciationsRequest[] = [];
    await page.route("**/_anki/fetchPronunciations", (route) => {
        const request = decodeRequestBody(route.request(), FetchPronunciationsRequest);
        lookups.push(request);
        const audio = request.addToMedia
            ? [new Pronunciation({ ...RECORDING, filename: "Es-hola.mp3", soundTag: "[sound:Es-hola.mp3]" })]
            : [];
        route.fulfill({
            contentType: "application/binary",
            body: Buffer.from(new FetchPronunciationsResponse({ audio }).toBinary()),
        });
    });

    // Turn auto-fill on for this note type: word in Front, audio in Back.
    await editableField(page, 0).click();
    await page.locator("button[title^=\"Find native pronunciation\"]").click();
    const panel = page.locator(".pronunciation");
    await panel.getByRole("combobox", { name: "Language" }).selectOption("es");
    await panel.getByText("Settings for this note type").click();
    await panel.getByRole("combobox", { name: "Word field" }).selectOption("Front");
    await panel.getByRole("combobox", { name: "Audio field" }).selectOption("Back");
    await panel.getByRole("checkbox", { name: /Fill the audio field automatically/ }).check();
    await page.keyboard.press("Escape");
    await expect(panel).toBeHidden();

    await editableField(page, 0).click();
    await page.keyboard.type("hola");
    await editableField(page, 1).click();

    await expect(editableField(page, 1)).toContainText("[sound:Es-hola.mp3]", { timeout: 10_000 });
    const autofill = lookups.find((r) => r.addToMedia);
    expect(autofill?.word).toBe("hola");
    expect(autofill?.lang).toBe("es");
    expect(autofill?.maxResults).toBe(1);
});
