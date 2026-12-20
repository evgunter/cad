# EMBEDCORNER: fix pass for horns-tip-to-tip (PR 9617), 2026-12-20

Review: `review/horns-tip-to-tip.md` on `origin/embedcorner/review-horns-tip-to-tip` (`f8220933ef`), of
head `2a475dc84f`. APPROVE-WITH-FIXES, 1 MAJOR, 4 MINOR, 6 NOTE. Common terms:
`briefs/fix-common-1220.md`. A second review runs on the head you push.

**First, fit to PR 9614.** `embedcorner/horn-far-corner` (PR 9614) has merged into main before this pass
(check; if it has not, stop and report). It relaxes guards (2) and (3) of `present_plane_corner`'s cut, so
the cut also happens with walls beside or a second corner past `V`'s line. Merge `origin/main` into this
branch and resolve `injective.rs`. **Keep the wedge's own absence test** (`beside.is_empty() &&
second.is_none()`): resolving the wedge's guard to "the cut's guards" would present a wedge with a wall
over it. Both reviews flagged this.

## TAKEN
1. **MAJOR: the tied-corner `Local` change moves a pinned slow-set row.**
   `rest_nested_strut::a_horn_and_a_sector_at_a_fillets_joint_are_parted_in_every_pose` pinned its two
   Interval cells (as built, a hundred out) at `AtJoint`; this PR's `present_vertex_corner` change alone
   reads them `Embedded` (review run 50564098654). PR 9614 re-pins the same cells `Embedded` by its own
   cut. After the merge: run the row, trace which path certifies each of those cells on the merged code
   (9614's cut, this PR's line reading, or both), and say so in the row's doc. Check that 9614's own
   mutant rows still red under its mutants on the merged code, and that this PR's M1 still reds a row.
   Report what you find; if a cell reads differently from 9614's pin, that is a finding, not a pin to move
   quietly.
2. **MINOR 1: "A corner tier 3 tied is reflex by no rounding" is false.** A full-turn tied corner is truly
   reflex and now gets `Local` (review run 50552903542). Either narrow the arm so a truly reflex tied
   corner stays `Structural` (preferred; pin it with the reviewer's full-turn probe as a row that reds when
   the narrowing is dropped), or correct the doc and show that every reading the corner falls through to
   is sound for a truly reflex tied corner.
3. **MINOR 2: refresh the evidence on your final head.** The gate witness, the mutant table and the
   editor-core/sweep probe were taken at `8e968c1182`, before `0e558b4427` changed
   `present_vertex_corner`. Re-take them on the head you push (the gate witness on a MEASUREMENT ONLY
   merge into the gate measure, as before).
4. **MINOR 3:** file rows for the two unscheduled deviations (the Positive-arm tied quadrant; the
   editor-core "beside it" refusals not re-taken), and pin the unpinned guard the review names, with a
   mutant.
5. **MINOR 4:** the wedge's doc cites the cut's guards "(2) and (3)" by number and says it is read where
   they hold; after 9614 that means walls and `O′` past `V`'s line. Reword it to the absence test it
   actually makes.
6. **Corrections:** the PR body says run 50541939093 passed (it concluded failure on one row red on main;
   say so); the sweep row's module doc says the wedge is "between its line and its arc's chord" (the code
   uses the greatest tangent slope; fix the doc).
7. **The P1 row** `a-horns-line-read-from-both-ends-keeps-its-reach-past-a-vertex-alone`: 9614 closes it
   in the tracker; do not change its status. If item 1 shows this PR alone also parts its witness, add a
   line to the row's doc saying so.

## YOUR CALL
The other NOTEs and the style findings: take every *sure* finding; take or argue down the rest in a line
of the PR body. Do not chase main's slow-set reds; they are not this PR's.
