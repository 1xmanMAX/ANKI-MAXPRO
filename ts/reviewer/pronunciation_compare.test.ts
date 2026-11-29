// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

import { describe, expect, test } from "vitest";

import { computePeaks, speedRatio, trimSilence } from "./pronunciation_compare";

describe("computePeaks", () => {
    test("takes the loudest absolute sample per bucket and scales to 1", () => {
        const samples = [0, 0.1, -0.5, 0.25, 0, -0.05];
        expect(computePeaks(samples, 3)).toEqual([0.2, 1, 0.1]);
    });

    test("never returns more buckets than samples", () => {
        expect(computePeaks([0.5, 0.25], 160)).toEqual([1, 0.5]);
    });

    test("silence stays at zero instead of dividing by zero", () => {
        expect(computePeaks(new Float32Array(4), 2)).toEqual([0, 0]);
    });
});

describe("trimSilence", () => {
    test("drops quiet buckets at both ends and shortens the duration to match", () => {
        const wave = { peaks: [0, 0.01, 1, 0.5, 0.02, 0, 0, 0], duration: 4 };
        expect(trimSilence(wave)).toEqual({ peaks: [1, 0.5], duration: 1 });
    });

    test("keeps quiet gaps between sounds", () => {
        const wave = { peaks: [0.5, 0, 0.5], duration: 3 };
        expect(trimSilence(wave)).toEqual(wave);
    });

    test("leaves an all-silent recording unchanged", () => {
        const wave = { peaks: [0, 0, 0], duration: 1.5 };
        expect(trimSilence(wave)).toBe(wave);
    });
});

describe("speedRatio", () => {
    test("is the user's duration over the native duration, to one decimal", () => {
        expect(speedRatio({ peaks: [], duration: 0.8 }, { peaks: [], duration: 1.2 })).toBe("1.5");
    });

    test("is unknown when either duration is zero", () => {
        expect(speedRatio({ peaks: [], duration: 0 }, { peaks: [], duration: 1 })).toBeNull();
        expect(speedRatio({ peaks: [], duration: 1 }, { peaks: [], duration: 0 })).toBeNull();
    });
});
