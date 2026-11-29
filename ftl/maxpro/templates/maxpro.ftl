## Anki MaxPro fork strings (English templates).
## Kept outside ftl/core so upstream translation updates never conflict.

## Menu

maxpro-menu = MaxPro
maxpro-menu-bulk-add = Quick Bulk Add...
maxpro-menu-settings = MaxPro Settings...
maxpro-menu-calibration = Confidence Calibration

## Quick bulk add

maxpro-bulk-add-title = Quick Bulk Add
maxpro-bulk-add-undo = Bulk Add
maxpro-bulk-add-hint = Paste one card per line: "question :: answer", "question<tab>answer", "term — definition", clozes with {"{{"}text{"}}"}, Q:/A: blocks, or a heading followed by a list.
maxpro-bulk-add-text = Text
maxpro-bulk-add-deck = Deck
maxpro-bulk-add-notetype = Note type
maxpro-bulk-add-cloze-notetype = Cloze note type
maxpro-bulk-add-tags = Tags
maxpro-bulk-add-cloze-auto = Automatic
maxpro-bulk-add-placeholder = What is the capital of France? :: Paris
maxpro-bulk-add-keep-html = Pasted text is HTML
maxpro-bulk-add-front = Front
maxpro-bulk-add-back = Back
maxpro-bulk-add-kind = Type
maxpro-bulk-add-kind-basic = Basic
maxpro-bulk-add-kind-cloze = Cloze
maxpro-bulk-add-kind-invalid = Needs fixing
maxpro-bulk-add-line = Line { $line }
maxpro-bulk-add-remove = Remove
maxpro-bulk-add-preview =
    { $count ->
        [one] Preview: { $count } card
       *[other] Preview: { $count } cards
    }
maxpro-bulk-add-skipped =
    { $count ->
        [one] { $count } line needs fixing and will be skipped.
       *[other] { $count } lines need fixing and will be skipped.
    }
maxpro-bulk-add-button =
    { $count ->
        [one] Add { $count } note
       *[other] Add { $count } notes
    }
maxpro-bulk-add-added =
    { $count ->
        [one] Added { $count } note.
       *[other] Added { $count } notes.
    }
maxpro-bulk-add-empty = Paste or type some text to see a preview.

## Confidence

maxpro-confidence-prompt = Confidence
maxpro-confidence-guess = Guess
maxpro-confidence-unsure = Unsure
maxpro-confidence-fairly-sure = Fairly sure
maxpro-confidence-sure = Sure
maxpro-confidence-tooltip = How likely are you to get this right? Pick a level (keys 1-4) to reveal the answer.
maxpro-confidence-hide-in-deck = Hide Confidence Prompt in This Deck
maxpro-confidence-show-in-deck = Show Confidence Prompt in This Deck

## Calibration graph

maxpro-calibration-title = Confidence Calibration
maxpro-calibration-subtitle = How often you were right at each confidence level you chose. Points on the diagonal mean perfect calibration.
maxpro-calibration-no-data = No confidence ratings yet. Choose a confidence level before revealing the answer.
maxpro-calibration-confidence-axis = Stated confidence
maxpro-calibration-accuracy-axis = Actual accuracy
maxpro-calibration-answers = { $count } rated answers
maxpro-calibration-brier = Brier score: { $score } (0 is perfect, lower is better)
maxpro-calibration-overconfident = On average you are { $points } points overconfident.
maxpro-calibration-underconfident = On average you are { $points } points underconfident.
maxpro-calibration-well-calibrated = Your confidence matches your results.
maxpro-calibration-point = { $confidence }% confident: { $correct } of { $total } correct ({ $accuracy }%)

## Why? (elaboration)

maxpro-why-button = Why?
maxpro-why-heading = Why
maxpro-why-dialog-title = Why Is This the Answer?
maxpro-why-dialog-hint = Explain the answer in your own words. Your explanation is shown below the answer in future reviews.
maxpro-why-stored-in-field = Saved in the note's "{ $field }" field (syncs to all devices).
maxpro-why-stored-locally = Saved on this computer only.

## Smart breaks

maxpro-break-title = Time for a Break
maxpro-break-message = You have been studying for { $minutes } minutes. A { $length }-minute break helps you remember more.
maxpro-break-take = Take a Break
maxpro-break-continue = Keep Studying
maxpro-break-started = Break started. Come back in { $minutes } minutes.
maxpro-fatigue-message = Your accuracy fell from { $baseline }% to { $recent }% in your latest answers. You may be tired; consider a short break.

## Settings

maxpro-settings-title = MaxPro Settings
maxpro-settings-confidence = Confidence calibration
maxpro-settings-confidence-enabled = Ask how sure I am before showing the answer
maxpro-settings-why = "Why?" explanations
maxpro-settings-why-enabled = Show the "Why?" button after the answer
maxpro-settings-why-field = Store explanations in this field when the note type has it
maxpro-settings-why-field-hint = Leave empty to keep explanations on this computer only. With a field name (for example "Why"), notes whose type has that field store the explanation there, and it syncs to every device.
maxpro-settings-breaks = Smart breaks
maxpro-settings-break-enabled = Remind me to take breaks
maxpro-settings-break-interval = Minutes of study before a break
maxpro-settings-break-length = Break length in minutes
maxpro-settings-fatigue-enabled = Warn me when my accuracy drops
maxpro-settings-fatigue-window = Answers in each compared group
maxpro-settings-fatigue-drop = Accuracy drop that triggers the warning (percentage points)
maxpro-settings-local-data = Confidence ratings, and explanations not stored in a field, are kept in a file next to your collection ({ $file }). They are not synced to AnkiWeb and are not included in Anki backups.
maxpro-settings-save = Save
maxpro-settings-saved = Settings saved.
