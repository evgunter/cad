(9804 reviewer) delta: c52300be7 -> 11bd40b717

**Verdict: not yet. Findings 1-4 change first; none needs a redesign.** The round-1 fixes hold. The rule the README now states ("work is never lost without the person being asked first") has four gaps, two of which I drove in Chromium.

How I checked: a wasm page of this head (opt-level 1) in the pre-installed Chromium, the app driver for rows, and round-trip.mjs run on good and broken pages. I did not run the suites, clippy, Firefox, Safari or a phone.

## Must change first

**1. should-fix, blocking (sure). A Cancel settles the download even when it was for something else.** `app/page.rs:269` `answer_no`, `session.rs:4001`.
- `answer_no` marks the download as looked for whenever `Loss::Download` is among the losses. If the question also names typed text, a person who cancels to keep the text has settled the download too.
- From then on `kept()` is `File`, so neither Open… nor the tab's close asks about it. By `loss::standing`, the View pane then says "no unsaved changes" (read from the code, not seen on screen).
- Row: `a_cancel_for_typed_text_does_not_settle_the_download`, red.

**2. should-fix, blocking (sure). Claim 2, followed through: yes, the file can be lost unwarned.** In Chromium with downloads denied:
- draw, Save As…: closing the tab asks;
- choose a file: the download question appears;
- Cancel, then close the tab: no prompt, and the whole document is gone.

Is it acceptable? For Open…, asking once is fair: the person just read the sentence. For the tab's close I think not. That prompt is cheap, it is the last chance, and "Cancel" does not say "I looked". Smallest fix for 1 and 2: let `asked` quiet Open… only, keep `beforeunload` on while the only copy is a download, and don't have the View pane say "no unsaved changes" on the strength of a Cancel. Cost: a person who does have the file gets one browser prompt on closing. If you prefer the present trade, 1 still needs fixing.

**3. should-fix, blocking (sure). Moves in the view are lost unasked, through Open… and the tab.** `loss.rs:44`.
- `losses` never reads `display().holds_frames()`. The Save As… hover (`download_note`, `page.rs:46`) tells the person those moves "stay in this tab only", so the program knows they would go.
- Scenario: draw, drag the free-move probe, Save As…, Cancel the download question. The tab then closes unasked. Open… reads the same `losses`.
- Either name them as a loss, or list them beside undone work as deliberately not counted, in `loss.rs` and the README.
- Row: `a_chosen_file_over_moves_in_the_view_asks`, red. It asserts the tab's close.

**4. should-fix, blocking (sure). Text still in a field is not asked about at the tab's close.** `drafts.rs:1844` `typed_texts`.
- A number typed over a width and not committed. On the way to Open… the press commits it; on the way to closing the tab nothing does. Row: `closing_the_tab_asks_over_a_number_still_in_its_field`, red.
- A new variable's name. `document_replaced` keeps it, so only the tab loses it. Row: `closing_the_tab_asks_over_a_new_variables_name`, red. Also seen in Chromium: open ring, type `wall_gap`, close, no prompt.
- By reading only, not driven: a create form's typed label (`creation_labels`), New…'s name and the δ text are missing the same way.
- Each is a few characters, so narrowing the README's sentence would also do. As written it is false.

**5. should-fix (sure). The PR body describes the old head.** It still says Open… asks only about "changes no file holds", "A download counts as saved once the browser accepts it", and "No CI job runs it". It does not mention `loss.rs`, the tab's close, `go_through`, `round-trip.mjs` or the `pages.yml` step. Fix it before merging; it needs no new review.

## Smaller

**6. nit (sure). Six of the driven rows in `web_files_review.rs` fail at `CAD_TOLERANCE_EPS` 1e-6 and 1e-12.** The restamp is only in the round-trip row; the driven rows hand over raw `DOCUMENTS` and are refused ("document ε 1e-9 conflicts with the process ε 1e-6"). As far as I read `ci.yml` and `nightly.yml`, no job runs the `app` rows at those values, so nothing goes red today. My new rows have the same limit.

**7. nit (likely). The `pages.yml` step makes the day's deploy depend on the npm registry.** `pages.yml:89` has no retry, and it sits before the artifact upload. An npm outage would read as a failed page.

## The claims

1. **One function, complete: broken.** Findings 3 and 4. Every asker does read `losses`. New… still replaces work unasked in both builds; that is your filed P1 row and I don't count it here.
2. **Download question: a person can lose the file unwarned.** Findings 1 and 2.
3. **The tab asks when something would be lost and never otherwise: second half held, first half broken (1-4).** Chromium, after a real click in the page:

| State | Closing the tab |
|---|---|
| fresh page | no prompt |
| file just opened | no prompt |
| file opened, then saved | no prompt |
| edited | asks |
| edited, then downloaded | asks, until the download question is cancelled |

4. **Nothing under the pointer moves: held.** The lane's row covers a question that shrinks. I added one that grows (a commit from the keyboard swaps the typed-text loss for "changes that no file holds"): the button stays put and the new sentence is drawn. Row: `the_buttons_stay_when_the_question_grows`, green.
5. **`pages.yml` step: held, apart from 7.** I ran the script with `playwright-core@1.56.1`, installed by the step's own npm line, and this container's Chromium in place of the runner's Chrome:

| Page | Result |
|---|---|
| good | exit 0, 21 s, 9665 bytes the same |
| patched to save one extra byte | exit 1, "the saved file is not the one opened" |
| `viewer.js` replaced by one that throws | exit 1 after 60 s |
| good, pinned to one core shared with a busy loop | exit 0, 24 s |

   It takes port 0, so there is no port clash. `channel: "chrome"` on the hosted runner is not tested.
6. **`go_through` is the only writer: held.** By grep, `self.page` is written there and nowhere else; the constructor and the driver both call it. In the `app.rs` and pane delta I found no desktop change in behaviour, by reading only.
7. **My changed rows: held at the default tolerance.** They still assert what I found (the desktop loss, the held mate, the refused field, the "unsaved document" words), and the round trip still compares every byte. The restamped round-trip row passes at 1e-6 and 1e-12 too; the driven ones are finding 6. I did not re-break the code to see them go red.

## Style questions

- One value, said one way: `Loss::said` is the only wording of a loss; good.
- A button does what its words say: "Cancel" also records that the person checked their downloads, which it does not say (1).
- Comments against code: the README's "Work is never lost…" paragraph (`README.md:470`) overstates (1-4). `loss.rs`'s module doc names two exclusions, undone work and tool picks; view moves are a third, unsaid.
- Nothing else in the delta to raise.

## Tests

`ux/web-files-reviewer-tests` at **4f5e43657a**, one commit on 11bd40b717, only `crates/viewer/tests/web_files_review.rs`. Five new rows, 4 red at head (named in 1, 3 and 4) and 1 green. The 10 rows already in that file pass at the default tolerance.
