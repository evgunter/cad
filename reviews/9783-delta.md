(9783 reviewer) Delta report, read and run at 66b614a431. I then read, but did not run, what the lane has added up to 7756634503.

VERDICT: merge after named fixes. The one MAJOR is already fixed by 69f16db2d1 (read only). Still needed: my row green at the new head, and D2 below. It took well over your 45 minutes: each build was 6 to 40 minutes here.

## Findings
- D1 MAJOR at 66b614a431 (sure, run), fixed in 69f16db2d1 (read): one bolt of a pattern is united with the plate. The weld then offers a plain "Add to the product", and the other two bolts stay behind. Pressing on them is refused with "write a binder". The new `held_together` keeps that mate and still leaves M5's blank out, by reading.
- D2 should-fix (sure): the PR body is out of date.
  - "Other placements that share its source follow it" is the opposite of your M7 ruling.
  - "It needs `ux/group-pick` before it merges" and the red test: PR 9819 has landed.
  - "once per landed document", and the cost paragraph, are from before the trial service.
- D3 nit (sure of the code; not seen on screen): words from the last answer are drawn as if current while a new trial is out. Buttons are greyed; words are not.
  - `into_world_label` (session/product.rs) drops `waits`, so its steps can name the previous document's bodies.
  - The same goes for `own_space_held`'s steps (pane/properties.rs), and for "no one press" when the last answer was DoesNot.
  - It lasts until the trial answers, which is longest on a document like the die. Drawing them dimmed would do.
- D4 nit (read, f686608659): `lands` now says an accept `Does` when the folder read refuses, so that button can be drawn and then refuse. It looks deliberate; the README's "drawn only where one press lands" doesn't mention it.
- D5 (read) The two `assert!`s on the drawing path could have taken the app down. 69f16db2d1 made them refusals. No random document tripped them.

## Your six points
1. M1-M8: HELD. My ten session rows are green, and so is the lane's app row for M3. Neither changed row is weaker in a way that matters: the M3 row drives the same click and also checks the group's box and the last member. The M7 row still checks the other plate, but never checks that the bolt arrived.
2. Generated documents: HELD. About 250 random walks of nine steps: fillets, splits, unions, cuts, patterns, copies, presses, undos. Every live product-door button was pressed at each step. None was refused, raised a product fault or left an unnamed change, and one undo restored each. Two limits: most copies are just called "Place", so the name check is weak, and only product-door offers were pressed, not the other finding offers. My first version flagged 7 presses; as far as I could tell, each was a new ⊔ over a body that had already failed.
3. Trial service: HELD. 12 random runs with a real worker (edits, undo, redo, drags, selection changes with a trial out), each live answer compared with a fresh session. None was wrong, and none stayed greyed. Closing or opening a document with a trial out: read only. An answer is kept only for its own generation and run, and generations never repeat.
   After Cancel the button stays greyed until Re-evaluate, with true words. On the web build trials run inline, so frames do wait there; the README's "no frame waits for one" is not true of it.
4. The README rule: BROKEN at 66b614a431 by D1. One more case, not a fault under your ruling but worth knowing: fillet the plate and the mated bolt, and the two fillets are one group. Then also subtract the original bolt from the original plate, and each fillet is offered alone. By reading, `held_together` keeps that.
5. Cost: I did not repeat the lane's app figure, so I can't call 31 against 20 noise for certain. What I timed is the session's part on the drawing thread, with 80 boxes and a real worker. Checks shut: worst frame 2.3 ms over 3 passes of all 80 bodies, so it does not explain 11 ms. Checks open: worst 11.8 ms. Both are under the bar. The die was not re-timed.
6. The flaky test: not the trial service. It fails 278 of 2235 runs with 16 at once, always "the settled app draws from an index", in `drawn_moved_for_three_frames`. That test uses the inline trier. Two sibling tests with the same helper fail the same way (19 and 14 of 192). The helper drew before the index worker had answered. f686608659 waits for it, which is the right fix (read).

## Merges (--remerge-diff, read)
89cde2d969, fdad358f73 and b3397e7f16: no fault found. One failure list (`Faults`) now serves both the offers and the placement editor. `expected_components` and `pieces_copied` are still there, so S5 stands for whichever of this and PR 9816 lands second.

## Rows
ux/group-reviewer-tests, 8859cd1e8b1976868b9fecdcc9ce7f3703eefc8c, one commit on 66b614a431, in crates/viewer/tests/review_9783_delta.rs:
- RED there: the_rest_of_a_family_stays_mated_to_the_plate_one_member_is_welded_to (D1). It should be green at 7756634503; please have the lane run it.
- GREEN: a_worker_never_answers_for_another_document.
- GREEN, slow and ignored: generated_documents (SEED and COUNT set the walks).
Clippy and the full suites not run.
