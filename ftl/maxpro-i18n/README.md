Translations for strings added by ANKI-MAXPRO.

Upstream translations live in the `core-repo`/`qt-repo` submodules, which this
fork can't modify. Files here use the same layout (`core/<lang>/<module>.ftl`)
and are appended to the submodule translations at build time
(see `rslib/i18n/gather.rs`). English source strings still go in `ftl/core`.
