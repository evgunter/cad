# Review brief — a line's chart cell the closing cannot narrow (PR 9145)

**PR** 9145, branch `scalar/a-line-cell-the-closing-cannot-narrow`, base `3220734c95f080fd2d22d32fe344ef4b3e82ad6c`. The FROZEN HEAD is named in your prompt.
**Row** `work/scalar/a-lines-chart-cell-the-closing-cannot-narrow-keeps-the-cells-length-as-its-reach.md`.
**Implementer brief** `briefs/a-line-cell-the-closing-cannot-narrow.md` on branch `scalar/briefs`.
**Ratified text** `crates/geom-core/README.md` DL5.2: the admitting door, and the ruling of `[ev]` PR 8145 that a searched crossing's check encloses the root. PR 8161 is the precedent that built `line_patch.rs`'s closing and its `Measure` fields.
**Tier** SINGLE, FULL (claims and style).

## Claims to falsify

1. **The count is what the PR says it is.** "95 closings in the default-eps fast set of `geom-brep`, `topo`, `sweep` and `step-import`; 0 `Depth`; widest kept 2.9e-13; every `f64` one at most 2e-15." The instrument was not committed, so rebuild it as a throwaway and re-take the count.
   - Say whether the PR's set misses a path that crosses a line with a spline chart: the slow set, python, the demos (`demos/tour` and `demos/wild`), or other eps values.
   - Look in particular for a shallow crossing near a patch seam, which is where the row said to look. Did the measurement build one?
2. **An `f64` `Unread` is closed in all but name.** The PR says that at `f64` an `Unread` stop is a few ulps wide. Find an `f64` `Unread` that is wider. A tilt toward tangency, a crossing at a knot line, or a high-degree rational patch are the likely places.
3. **The stored reach encloses the root wherever the closing stops short.** On the knots-at-1e10 fixtures (saddle and spline wall), and on any other un-narrowed case you build, compute the true root independently and check it lies inside the bracket the face reading stores or refuses with. A bracket that misses its root is a MAJOR.
4. **Refusing the un-resolved crossing is the ruled outcome.** In `a_lines_crossing_a_spline_charts_parameters_do_not_resolve_is_unstored`, the door refuses the bracket's middle (`StoreRefusal::Unadmitted`), and the face reading hands back `FaceCrossings::Unstored`.
   - Read DL5.2 and PR 8145's ruling: does the admitting door's check for a searched crossing read the bracket that encloses the root, or a point of it?
   - If it should read the bracket, a sound wide bracket is admitted with its reach, and this row pins a refusal the ruling forbids.
   - If it reads the middle, say where the ruling says so.
   - Either way, say what a body at that crossing then does: refuses, escalates, or builds.
5. **The trim-edge row reads `OnEdge` for the right reason.** Repeat the PR's mutant (the advance read off the walk's cell instead of the closed region) and confirm it goes red. Add one more mutant: widen the stored reach by a factor, and see whether the row notices. Check that the line really crosses on the trim edge, the rim at z = −1 inside a chart over z ∈ [−1, 2], and not merely near it.
6. **The fixture's lift is legitimate.** The spline-wall fixture lifts `RechartUnvouched` through `lifting_rechart_refusals_for_tests`. Read that helper's doc and its other callers, and say whether this use matches what the lift is for, or hides a refusal the reading should face.
7. **Rows only.** Confirm the PR changes no production code: the closing, the door and the face reading are byte-identical to the base. Also confirm the row's dated section states the measurement as taken.

## Context the PR does not carry

- `scalar/the-composite-states-its-enclosure` (PR 9147) works on the composite's brackets in `cross.rs` and `composite/`. The PR's sweep left that ground to it.
