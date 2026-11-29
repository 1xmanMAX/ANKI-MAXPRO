// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html
import { getDeckNames, maxproExamPlans } from "@generated/backend";

import type { PageLoad } from "./$types";

export const load = (async () => {
    const [decks, plans] = await Promise.all([
        getDeckNames({ skipEmptyDefault: false, includeFiltered: false }),
        maxproExamPlans({}),
    ]);
    return { decks: decks.entries, plans: plans.plans };
}) satisfies PageLoad;
