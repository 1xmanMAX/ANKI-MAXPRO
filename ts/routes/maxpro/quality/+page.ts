// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html
import { maxproQualityReport } from "@generated/backend";

import type { PageLoad } from "./$types";

export const load = (async () => {
    const report = await maxproQualityReport({ search: "", limit: 0 });
    return { report };
}) satisfies PageLoad;
