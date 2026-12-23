(9820 reviewer) Delta read, 364bd70bb9 → 31fc3af2c6d3ac4de7ae2cfcc949c4151044b060.

VERDICT: merge after two named fixes. Both majors and the section-number finding are fixed at the cause. One new case sends a person round in circles, and the PR body still describes the old sentence.

## Fix before merging
**A (should-fix). A circle or split circle in the FIRST section, with two later sections of different counts, never gets past the refusal.** `crates/sweep/src/skin.rs`, `first_changes = … a.splits()` (sure, red test)
- Sections: circle, rectangle (4), hexagon path (6). Following the sentence each time:
  1. write "A" as a split circle of 4 arcs (to join "B")
  2. split "A" into 6 arcs (to join "C")
  3. split "A" into 4 arcs (to join "B"), and so on.
- Each step is right for the pair it names. The two later sections are the ones that disagree, and nothing says so.
- Only "a loop that splits, first" can do this, because only it is ever asked to go down. A first path or rectangle is only asked for more points, so by reading it ends.

**B (should-fix). The PR body is stale.** (sure) "What a person sees" still quotes "There is no way through yet for a circle", "add 4 points… start both", "hole 1 of…" and "A circle gets no recourse". It also names the deleted test `a_loft_refusal_counts_the_vertices_an_author_wrote`, and says the bare kernel calls two smooth arcs a circle, which it no longer does. The body is this repo's record of the change.

## Your four
1. **Advice can be followed and gets past the refusal: held for two sections, broken for three (A).**
   - Test over circle, split of 3 and 6, rectangle, and paths of 3, 5 and 8 points: every unequal pair, both orders, as outline and as hole. The verb always fits the form, following it builds, and no strut turns past 90°. The other outline's start stays fixed, so some new starts fall mid-side.
   - By hand in the app: rectangle/circle → split circle, phase -0.75 pi, radius reset: builds. Rectangle/split circle of 7 → "split Profile 2 into 4 arcs": builds, with the phase already aimed.
   - Rectangle → path: I followed it through editor-core with the editor's step kinds, not by clicks. The path editor's verb menu does offer the straight continuation it needs.
   - Paths here are straight-sided. Adding a point on an arc or beside a fillet was not tried.
2. **Named truly: held.** With holes, each side says its own pane number ("loop 0 of A", "loop 1 of B" when A wrote its hole first). The section with no id: the index is now 0-based at `persist/check.rs:2347` and `ordinal` is applied once where it is said, so there is no double count (by reading; I did not run `loft_section_ids`).
3. **Nothing newly refused, no unintended words: held, by reading.** `check_shapes` keeps its two conditions; only the payload changed. One other refusal's words changed, on purpose: `JUNCTION_TURN_LEVER` now offers `.continue_to(p)`, which answers my finding 4. No other copy of the old text is left outside `work/`.
4. **My three red rows are green for the right reason: held.**
   - Circle: only the "no way through" assertion had been red, and the sentence now names the split circle and its aim.
   - Rectangle: asked to be drawn as a path, by its form.
   - Station: `ordinal` at `edit.rs:2747`.
   - The lane's own `each_form_is_asked_for_what_it_can_take` pins the full endings and builds the result, which is stronger than my negative checks.

## Nits (not gating)
- `skin.rs`, the kernel's own text: "(a circle by `circle_split`)" is said for every pair, a square and a triangle included. Fine for an API reader. (sure)
- `drive.rs` now tells Properties from the card by position, which closes my note on it.
- `LoopForm` drops the kernel's guess, so there is one judge of "is a circle" now. Good.

## Tests
`ux/loft-refusal-reviewer-tests`, 0fb27f4ea1476af0fd1d376dd57421e6539903dc, one commit on 31fc3af2c6, in the lane's own file `a_loft_refusal_asks_for_what_the_loop_can_take.rs`:
- RED: `delta_a_first_circle_between_two_counts_is_not_sent_round` (A).
- Green: `delta_every_pair_of_forms_followed_as_worded`. It takes about 50 s unoptimised, so trim it or list it as slow if you keep it.
The lane's other 11 tests in that file pass here. I left out the gate and full suites, as you asked.
