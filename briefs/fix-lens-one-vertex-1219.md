# EMBEDCORNER: fix pass for lens-one-vertex (PR 9520), 2026-12-19

Review: `review/lens-one-vertex.md` on `origin/embedcorner/review-lens-one-vertex` (`2a716018c1`),
of head `40b7b03c4d`. APPROVE-WITH-FIXES, 0 MAJOR, 5 MINOR, 4 NOTE. Common terms:
`briefs/fix-common-1219.md`.

## TAKEN
1. **M1: `from_start` slot order** (`tied_vertex.rs:375` and `:393`). Swapping the slots leaves
   every row green. Find out whether the swapped order can certify wrongly or only refuses, and
   build the shape that shows it. Then pin the order with a row that goes red under the swap. If no
   shape can tell the orders apart, say so with the argument, and say whether the code then needs
   the order at all.
2. **M2: rows on main for the switches only the gate holds.** Of the reviewer's 19 switches, 11
   survive everything main's CI runs. Add `topo` unit rows that red each of them, at least
   `through_of`'s closed-lens arm, the far-end flip and the by-end tie ask in `present_line_corner`
   and `lens_graph`, and `End::leaving`. The body row stays green under every switch; say in its
   doc what it does guard, or make it guard something.
3. **M3: the body row on the gate.** Use the struct-update idiom for `Budgets` (common terms). The
   reviewer found both rows then fail at the first pose on the gate: the gated split is refused
   `Uncertified` at `Vertex(2v1)` with `Departure`. Measure that on a gate merge of your own
   (MEASUREMENT ONLY branch); if it is a gate-side remainder, file a row naming it, and say in the
   body row's doc what the gate does today. Do not weaken the row on main.
4. **M5: `closed_beside`.** Restrict it to lines, or argue in its doc why any open edge is sound,
   and pin what you keep. Correct the doc's "the loop's end is the tie's", which holds only for the
   lens and horn arms. Add `leaves_curve` and `curve_onward` to the PR's sweep hit-list with the
   reason each fails safe. Pin `whole_turn` for the closed lens, or argue it away.
5. **The correction on claim 6:** the three failures the PR body calls local artefacts are real on
   hosted CI on main too (slow set). Say that in the PR body, not that they are local.

## NOT YOURS
**M4: coupling with PR 9516.** 9516's `horn_graph` calls `LensVertex::tied` with the old
five-argument signature. This PR lands first; 9516 is fitted to it afterwards. Do not change 9516.
Do say in the PR body which end a caller must ask and why, so 9516 can follow it.

## YOUR CALL
NOTEs and the style section: take every *sure* finding; take or argue down the rest in a line of the
PR body.
