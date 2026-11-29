// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html
import { defaultsForAdding, getDeckNames, getNotetypeNames } from "@generated/backend";

import type { PageLoad } from "./$types";

export const load = (async () => {
    const [decks, notetypes, defaults] = await Promise.all([
        getDeckNames({ skipEmptyDefault: false, includeFiltered: false }),
        getNotetypeNames({}),
        defaultsForAdding({ homeDeckOfCurrentReviewCard: 0n }),
    ]);
    return { decks: decks.entries, notetypes: notetypes.entries, defaults };
}) satisfies PageLoad;
