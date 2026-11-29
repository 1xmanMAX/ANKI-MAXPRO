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
