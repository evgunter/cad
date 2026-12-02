# EMBEDCHART — review: torus-wall-corner

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8053, branch `embedchart/torus-wall-corner`.
- **Frozen head**: `d9a75f535efc94d5f715f9a6bb2737a73616affb`.
- **Implementer brief**: `briefs/torus-wall-corner.md` and
  `briefs/trace-then-fix-common.md`.
- **Row**: `work/embedchart/a-torus-wall-meeting-another-wall-or-a-parallel-reads-no-corner.md`.
- **Probe branch**: `embedchart/torus-wall-corner-review-<your letter>`.

No witness turns on this PR: the plane's side is still unread, and
`embedchart/chart-image` (PR 8050) builds it. So the suite cannot catch
an over-certifying torus reading here. Fixtures and mutants are your
main tools. Where it helps, measure under the presentation probe
(`TMP_CVP`/`TMP_CVS` on
`origin/embedchart/torus-wall-corner-measure`), or on PR 8050's head
merged with this one.

## Claims to falsify

1. **The wall/parallel run is `present_corner`'s existing "one run
   through the vertex", with its guards unchanged.** Only the curves
   that reach it are new: `Form::Wall`, using `WallImage::psi`.
   - Check that `Form::Wall`'s zero and rate are enclosed soundly over
     a box, including near the wall's turning points.
   - Check that `run_params`, which gives a parallel's share its
     parameters on the circle, is outward and picks the right side of
     the vertex.
   - Build a reflex wall/parallel corner whose run is no graph, or
     whose parallel leaves the face, and see whether it certifies.
2. **`present_walls` reads two wall arcs moving `v` the same way
   through `V` as one graph over `v`.** Its premises are step 1 (same
   advance; `on_vertex`; far ends past the columns; copies a turn of
   `v` away), step 2 (`u` narrower than a turn; `only`) and step 3
   (one face side).
   - Check that the PR's "far end in the columns" defence really is
     covered by `only`.
   - Try an oval split at a vertex where the two arcs are one oval
     with a cusp-like turn.
   - Try two spirics tangent at `V`.
3. **The `Form::of` contract change is safe for every reader.** It
   admits a torus wall rim, so `reads_curve` is true for it. Check the
   PR's list of readers (`beside_curve`, `reading`'s `Conic` arm,
   `Reading::Curve`, `present_curved`) against the code, and grep for
   any it missed.
4. **The `run_from_line` refactor leaves behaviour on a plane
   unchanged.** Confirm it with a mutant or a census over plane
   bodies.
5. **The mutants go red; the "far end" defence is real.** Write one the
   PR did not run.
6. **The re-pins are honest.** Two unit rows moved from refusing to
   read, and their fixtures were corrected for "inconsistent loops".
   Check the correction is the loop the corner really has, not a
   fixture bent to pass.
7. **The census door shows nothing moved on main bodies.**
   Independently confirm that no verdict moved on bodies the PR did
   not ask.

## Siblings

- PR 8028's `curve_onward`, the wedge row.
- EMBED's PR 7974 reads the column typing.
- EMBEDCORNER touches `present_corner`.

Note any conflict, but do not resolve it.

## Out of scope

- The filed design question on a run turning square at its vertex.
- The red rustdoc gate on main.
- The `ruled_region_rows` and box-top graze reds, which are GREEN's.
