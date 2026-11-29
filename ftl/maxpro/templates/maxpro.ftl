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
maxpro-settings-save = Save
maxpro-settings-saved = Settings saved.

## Phase 3: menu

maxpro-menu-quality = Card Quality Review...
maxpro-menu-exam = Exam Mode...
maxpro-menu-ai-settings = AI Card Generation Settings...

## Answer button suggestion. $button is the name of an answer button.

maxpro-hint-wrong = Suggested: { $button } (the typed answer does not match)
maxpro-hint-lucky = Suggested: { $button } (right, but with low confidence)
maxpro-hint-if-correct-low = If you got it right: { $button } (you were not sure)
maxpro-hint-confident = If you got it right: { $button }
maxpro-hint-fast-and-sure = If you got it right: { $button } (sure and quick)

## Main screen

maxpro-home-today = Today: { $done } / { $goal } answers
maxpro-home-streak =
    { $days ->
        [one] Streak: { $days } day
       *[other] Streak: { $days } days
    }
maxpro-home-grace = grace days used this week: { $used } of { $total }
maxpro-home-exam =
    { $days ->
        [0] Exam: { $deck } is today
        [one] Exam: { $deck } in { $days } day
       *[other] Exam: { $deck } in { $days } days
    }

## Settings page additions

maxpro-settings-suggestion = Answer button suggestion
maxpro-settings-suggestion-enabled = Highlight the button that matches your confidence and the result (for example Hard after a correct guess)
maxpro-settings-sync = Sharing between devices
maxpro-settings-sync-enabled = Share confidence ratings and explanations through the media folder
maxpro-settings-sync-hint = Each device writes files named _maxpro_… to the media folder, which AnkiWeb syncs as media. Check Media keeps them. Other Anki clients just carry them along.
maxpro-settings-goal = Daily goal and streak
maxpro-settings-goal-enabled = Show the daily goal and streak on the main screen
maxpro-settings-goal-answers = Answers per day
maxpro-settings-goal-grace = Grace days per week (missed days that do not break the streak)
maxpro-settings-exam-max-retention = Desired retention on exam day (%)
maxpro-settings-local-data-v2 = Confidence ratings, and explanations not kept in a field, are stored in a file next to your collection ({ $file }). It is included in backups and .colpkg exports, and shared between devices through the media folder if enabled above.

## Card quality review

maxpro-quality-title = Card Quality Review
maxpro-quality-hint = Checks based on the "20 rules of formulating knowledge": keep cards short, use clozes for lists, avoid yes/no and ambiguous questions, merge near-duplicates and rework leeches. Nothing changes until you act.
maxpro-quality-search = Search
maxpro-quality-run = Check
maxpro-quality-checked =
    { $count ->
        [one] { $count } note checked.
       *[other] { $count } notes checked.
    }
maxpro-quality-truncated = Only the first issues are shown; narrow the search to see the rest.
maxpro-quality-empty = No issues found.
maxpro-quality-question = Question
maxpro-quality-reason = Issue
maxpro-quality-kind-long-question = Long question ({ $chars } characters): split it into smaller cards.
maxpro-quality-kind-long-answer = Long answer ({ $chars } characters): ask for one fact at a time.
maxpro-quality-kind-enumeration = List of { $items } items without cloze: use one cloze per item, or several cards.
maxpro-quality-kind-yes-no = Yes/no answer: ask for the fact itself, so you cannot guess.
maxpro-quality-kind-ambiguous = Same question as another note with a different answer: add context.
maxpro-quality-kind-near-duplicate = { $percent }% similar to another note: merge or delete one.
maxpro-quality-kind-leech = Leech ({ $lapses } lapses): rewrite it, add a mnemonic or suspend it.
maxpro-quality-short-long-question = Long question
maxpro-quality-short-long-answer = Long answer
maxpro-quality-short-enumeration = List
maxpro-quality-short-yes-no = Yes/no
maxpro-quality-short-ambiguous = Ambiguous
maxpro-quality-short-near-duplicate = Near-duplicate
maxpro-quality-short-leech = Leech
maxpro-quality-edit = Edit
maxpro-quality-edit-other = Other note
maxpro-quality-tag = Tag for review
maxpro-quality-suspend = Suspend
maxpro-quality-select-all = Select all
maxpro-quality-done =
    { $count ->
        [one] Done ({ $count } note).
       *[other] Done ({ $count } notes).
    }

## Exam mode

maxpro-exam-title = Exam Mode
maxpro-exam-hint = Set the date of an exam for a deck. As the date approaches, its desired retention rises step by step up to the value in the settings, and today's new card limit is raised if needed to see every card in time. When the exam is over, the deck goes back to normal.
maxpro-exam-deck = Deck
maxpro-exam-date = Exam date
maxpro-exam-set = Set
maxpro-exam-remove = Remove
maxpro-exam-none = No exams set.
maxpro-exam-days-left =
    { $days ->
        [0] Today
        [one] { $days } day left
       *[other] { $days } days left
    }
maxpro-exam-retention = Desired retention: { $planned }% (normally { $base }%)
maxpro-exam-new = New cards: { $new } of { $total }
maxpro-exam-new-per-day = New cards per day needed: { $needed } (preset: { $preset })
maxpro-exam-recall = Predicted recall on exam day if you stopped now: { $percent }%
maxpro-exam-weak = Weak cards (below 80% on exam day): { $count }
maxpro-exam-weak-deck = Study weak cards
maxpro-exam-weak-deck-name = Exam - weak cards
maxpro-exam-fsrs-off = FSRS is off: desired retention only affects scheduling with FSRS enabled (Deck Options).
maxpro-exam-forecast = Forecast until the exam
maxpro-exam-forecast-reviews = Scheduled reviews
maxpro-exam-forecast-new = Planned new cards

## AI card generation

maxpro-ai-title = Generate with AI
maxpro-ai-hint = Paste text or choose a PDF or Markdown file. The cards appear in the preview below, where you can edit them before adding.
maxpro-ai-source = Source text
maxpro-ai-generate = Generate cards
maxpro-ai-generating = Generating…
maxpro-ai-pick-file = Choose PDF or Markdown…
maxpro-ai-settings = AI settings…
maxpro-ai-not-configured = Set up a provider and your API key in AI settings first.
maxpro-ai-error = Card generation failed: { $error }
maxpro-ai-file-error = Could not read the file: { $error }
maxpro-ai-file-loaded = Loaded { $name }.
maxpro-ai-settings-title = AI Card Generation
maxpro-ai-provider = Provider
maxpro-ai-provider-openai = OpenAI or compatible server
maxpro-ai-provider-mock = Simulated (offline, for testing)
maxpro-ai-base-url = API address
maxpro-ai-model = Model
maxpro-ai-api-key = API key
maxpro-ai-max-cards = Maximum cards per request
maxpro-ai-language = Card language (empty: same as the text)
maxpro-ai-key-local = The key is saved only in this computer's profile. It is never stored in the collection, never synced and never included in exports. The text you send goes to the provider you chose.
