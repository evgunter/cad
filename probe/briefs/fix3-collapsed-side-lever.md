# Third fix list: a collapsed side reads its lever (PR 9698), after the second delta reads

You are the implementer of PR 9698 (`boxfinish/collapsed-side-lever`). Both second delta reads of `d7676ab601` are NOT-MERGEABLE-AS-IS, on the **same one MAJOR**.

What held under both:
- the cap (8 × 8 to 32 × 32 cells read their side, each flip named);
- `Spent`;
- the corner row and the seam;
- `held_domain` as an open-channel test;
- every former side on the sweep and step-import slices: no face moved from a side to `Spent`, and no read changed sign.

This is the ONE list to act on: the orchestrator's adjudication of both reads. `docs/prompts/implementer-discipline.md` still binds you. Keep this fix pass narrow. Item 1 is the only code change I need for merge; the rest are rows, a file and the body.

**Before anything else**, merge main, then both review branches:
- `boxfinish/review-collapsed-side-lever-1` @ `e70180c1d5` adds three rows in `spline_trim_review_rows.rs`:
  - `no_side_is_read_past_a_tile_that_may_yet_be_quartered` is green;
  - `a_face_reads_its_side_whatever_its_charts_knot_domain` is `#[ignore]`d and RED (item 1);
  - `a_sharp_crease_into_a_collapsed_side_is_not_read_as_a_fold` is `#[ignore]`d and RED (item 3).
- `boxfinish/review-collapsed-side-lever-2` @ `d0b0ceac47` adds four rows in `spline_trim_area_rows.rs`:
  - `a_face_along_the_far_side_of_a_chart_ending_near_zero_reads_its_side` is RED (item 1);
  - `a_rational_piece_along_the_far_side_reads_its_side` is RED (item 2);
  - `a_wall_to_an_apex_from_a_sharply_turning_rim_reads_its_side` is RED (item 3);
  - `a_fold_two_quarterings_under_a_collapsed_side_reads_no_side` is green.

Keep every row. Fold rows that pin the same defect, and say which.

## Must-fix

1. **A face on a chart whose knot domain is off zero still reads no side.** Both reads found it, and both demonstrated it.
   - The defect: `Tiling::speeds_over` tests a box against `held_domain` in held coordinates, then moves it back with `moved_out(held, self.origin)` and matches it to tiles in chart coordinates. Where the far end is much smaller in magnitude than the span, `(d1 − d0) + d0` lies strictly past `d1` even rounded down. The far-side pieces then meet no tile, the rung has no speed bound, and the face reads `NoLever`, or `Spent` once the budget runs out meanwhile.
   - The reach:
     - one read: 50 of 250 domes (30 `NoLever`, 20 `Spent`);
     - the other: 4 of 150 seeded domains, all on both channels.
     - `main` reads all of them `Positive` and names every flipped top.
   - One read also found its own earlier helper wrong. `dome_on` writes the end knot as `from + (to − from)`, which bakes the rounding into the fixture, so the PR's far-side row does not test the domains it names. Re-write `dome_on`'s end knot as the stated number, and say in the body that the earlier row's domains were not what it claimed.
   - Fix it at the cause: one box, one coordinate system. Read the box against the tiles in the same coordinates the domain test uses, by holding the tiles' rects about the same origin or by one function that does both. Do not round once more in the other direction.
   - Both reviewers' domain rows go green.
   - Re-run the 150-domain and 250-dome shapes (ask the reviewers for their generators if you need them) and give the counts.
2. **A rational far-side piece reads `NoLever`.** Both reads found it.
   - The numbers: 22 of 63 in one read; 302 of 400 weighted domains in the other, against 1 of 400 at weight 1. The body says "can still read an ulp past". The measured reach is about three in four when the piece is rational.
   - If item 1's fix closes it, un-ignore the row.
   - If not, keep the row `#[ignore]`d citing a filed P2 row (BOXFINISH) with both reads' numbers, and give the body the measured reach.
3. **An honest wall spends the budget on the fold test, file it.** Both reads found it.
   - One read: a tent creased into a collapsed side, with wings 99° to 164° apart. The other: a cone from an apex over a sharply turning rim (middle control point 20 to 200 out).
   - Both read `Spent` at every ε. The apex tiles have no element and opposed normals at every depth, so the pair never resolves.
   - `main` read these `NoLever`, so nothing `main` had is lost. Do not fix it in this PR.
   - File one P2 row (BOXFINISH) for the fold evidence as a class. Give it:
     - both fixtures;
     - that `Fold` versus `Spent` is decided by whether the budget ran out first, so no fixture reads `Fold` by name;
     - that the evidence is one point-sampled normal per tile, read with a raw `< 0.0` on the value channel, with no band.
   - The two reviewers' rows stay `#[ignore]`d, citing it. Narrow claim 2 in the body to what holds.

## Rows and body

4. **Unpinned terms.** Both reads found mutants that no row sees:
   - `Tiling::unresolved` always false: both reviewers pushed a row for it, so fold the two;
   - a fold pair read with the budget spent named `Fold` instead of `Spent`;
   - the first tiling charged against the budget;
   - `borders` → `touches` in `fold_pairs`.

   Add a row for the first-tiling charge: a many-cell chart that needs quarter reads to decide. For the other two, add a row if one is cheap; if not, say why in the mutant table. Re-run the mutant table on the new head and put it in the body.
5. **Cost, in the body.** Every collapsed-side wall now runs its quartering to the budget's end.
   - The former-`NoLever` median goes from 65 µs to 3.2 ms on one slice (max 42 ms).
   - Step-import's total goes from 10.5 to 627 ms over 716 reads.
   - A one-cell triangle wall goes from 0.8 to 13 ms.

   State these, and say whether a cheaper stopping rule is in reach. If one is and it is small, take it; otherwise name it in item 3's row.
6. **`Spent` covers three causes** (the cap, a suspected fold, and before item 1 a piece meeting no tile). After item 1, its doc should list what remains.

When done: push, and report the head, the counts from item 1's re-run, what item 2 came to, and what you filed. The reviewers then confirm the delta.
