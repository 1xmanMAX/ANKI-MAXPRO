// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

import { MaxproCalibrationResponse } from "@generated/anki/maxpro_pb";
import { expect, test } from "vitest";

import { calibrationPoints, verdict } from "./calibration";

function response(overconfidence: number, total = 10): MaxproCalibrationResponse {
    return new MaxproCalibrationResponse({ total, overconfidence, buckets: [] });
}

test("calibrationPoints computes accuracy and scales markers by answer count", () => {
    const data = new MaxproCalibrationResponse({
        total: 104,
        buckets: [
            { confidencePercent: 50, total: 4, correct: 1 },
            { confidencePercent: 95, total: 100, correct: 90 },
            { confidencePercent: 75, total: 0, correct: 0 },
        ],
    });

    const points = calibrationPoints(data, 4, 14);

    expect(points.map((p) => [p.confidence, p.accuracy])).toEqual([
        [50, 25],
        [95, 90],
    ]);
    expect(points[1].radius).toBe(14);
    expect(points[0].radius).toBeCloseTo(4 + 10 * Math.sqrt(0.04));
});

test("verdict reports over- and underconfidence outside the margin", () => {
    expect(verdict(response(12))).toBe("overconfident");
    expect(verdict(response(-8))).toBe("underconfident");
    expect(verdict(response(5))).toBe("calibrated");
    expect(verdict(response(30, 0))).toBe("none");
});
