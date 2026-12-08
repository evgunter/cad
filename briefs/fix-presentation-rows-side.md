# Fix: seven presentation rows assert a zero without the face's side (P2, cost C)

Row: `work/embedchart/presentation-rows-assert-a-zero-without-the-side-the-face-is-on.md`. Read it whole. Discipline: `briefs/trace-then-fix-common.md`. This is a test-strength fix: no production code changes, unless a flip reveals a real bug (then stop and report).

Context: today's PR 8747 review found a row (`two_faces_on_one_side…`, since replaced) where a uniform side flip survived. Rows that do not read the side are a recurring blind spot.

## Steps
1. **Measure first.** Run the four flips the row names, over the whole `injective::` set and the suite file, on current main, and report which survive:
   - `above` in `graph_read`;
   - `above` in `present_wall`;
   - `sigma` in `present_line_corner`;
   - `sigma` in `present_plane_corner`.
   Include any newer arms carrying a side that main now has (since PR 8747, `cylinder_run` presents through `graph_read`; and check `present_curved`'s own `above`, if any). Survivors are the target.
2. **Fix.** For each of the seven rows, and any other row the sweep finds matching `Zero::Curve(_, ..)` / `Zero::Side(..)` without reading the side: assert the side the fixture's face is on, derived from the fixture's geometry, not copied from the current output.
3. **Re-run the flips.** No survivor. If a flip survives because no row's fixture can tell the sides apart in that arm, add a row that can, or report why one can't be built.
4. **Sweep** the suite files for the same pattern, and list the hits in the PR body.
5. **Close the row** in the PR.

One Opus reviewer. Branch `embedchart/presentation-rows-side`. Open the PR against main when the gate is ok. Report the number and head via send_message to "@parent". Don't merge.
