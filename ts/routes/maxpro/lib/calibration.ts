// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

// Anki MaxPro: turn calibration data from the backend into plot points and
// a short verdict for the calibration graph.

import type { MaxproCalibrationResponse } from "@generated/anki/maxpro_pb";

export interface CalibrationPoint {
    /** stated confidence, 0-100 */
    confidence: number;
    /** actual accuracy, 0-100 */
    accuracy: number;
    total: number;
    correct: number;
    /** marker radius, growing with the square root of the answer count */
    radius: number;
}

export type Verdict = "overconfident" | "underconfident" | "calibrated" | "none";

/** Within this many percentage points, confidence counts as calibrated. */
export const CALIBRATED_MARGIN = 5;

export function calibrationPoints(
    data: MaxproCalibrationResponse,
    minRadius = 4,
    maxRadius = 14,
): CalibrationPoint[] {
    const buckets = data.buckets.filter((b) => b.total > 0);
    const largest = Math.max(1, ...buckets.map((b) => b.total));
    return buckets.map((b) => ({
        confidence: b.confidencePercent,
        accuracy: (b.correct * 100) / b.total,
        total: b.total,
        correct: b.correct,
        radius: minRadius + (maxRadius - minRadius) * Math.sqrt(b.total / largest),
    }));
}

export function verdict(data: MaxproCalibrationResponse): Verdict {
    if (data.total === 0) {
        return "none";
    }
    if (data.overconfidence > CALIBRATED_MARGIN) {
        return "overconfident";
    }
    if (data.overconfidence < -CALIBRATED_MARGIN) {
        return "underconfident";
    }
    return "calibrated";
}
