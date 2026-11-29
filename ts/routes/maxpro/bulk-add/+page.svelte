<!--
Copyright: Anki Software, LLC and contributors
License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html
-->
<script lang="ts">
    import "../maxpro-base.scss";

    import type { PageData } from "./$types";
    import BulkAddPage from "./BulkAddPage.svelte";

    export let data: PageData;
</script>

<BulkAddPage decks={data.decks} notetypes={data.notetypes} defaults={data.defaults} />
