# EMBEDCHART — review: node-corner

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8052, branch `embedchart/node-corner`.
- **Frozen head**: `325be1e81c07871805b4e3f5488cc4e34f051e69`.
- **Implementer brief**: `briefs/node-corner.md` and
  `briefs/trace-then-fix-common.md`.
- **Row**: `work/embedchart/a-cylinder-node-reads-no-corner-of-its-two-ellipses.md`.
- **Measure branch**: `origin/embedchart/node-corner-measure`
  (`cdced8d874`, census door).
- **Probe branch**: `embedchart/node-corner-review-<your letter>`.

At a node of two equal cylinders with meeting axes, the PR reads two
of the three corner kinds:
- the vertex alone, by the quadrant of the two arcs
  (`present_curves_corner`), parted by `wedges_apart`;
- one ellipse shared, by reading the shared arc alone with the other
  arc decided onto its face side (`leaves_curve`), parted by the shared
  ellipse's plane.

## Claims to falsify

1. **The two-curve quadrant is decided on the curves' interval
   tangents, never on the `f64` axes.** Both curves must leave into the
   open quadrant, per axis and per curve, and near-parallel tangents
   get no quadrant. Build a corner whose `f64` axes order the sector one
   way and whose true tangents order it the other, and see whether the
   reflex sector certifies.
2. **A curve beside a curve is read soundly.** The other curve's height
   over the read curve's graph is zero at the vertex. Its rate is
   decided strictly toward the face side over every piece meeting `R`,
   the column advance has one sign, and other copies miss `R`. Try:
   - an other curve tangent to the read one at the vertex;
   - one whose height changes sign inside `R`;
   - a periodic chart where a copy re-enters `R`.
3. **Composition with curve-corner (PR 8028).** A curved other edge
   decided onto the face side is read alone. Otherwise, on a chart with
   no periodic axis, it is read as curve-corner's run. Check that the
   dispatch order cannot send a corner that only `curve_onward` reads
   soundly into `leaves_curve`, or the reverse.
4. **The re-pins are honest.** Four curve-corner rows in `injective.rs`
   and its random search are re-pinned, and each reading-alone case is
   checked as a superset (no face point of the cell across the read
   conic). Check that superset check is the claim the reading actually
   needs. Check the pencil row's re-pin: above each cut the corner is
   read; below it the corner still refuses.
5. **The mutants go red.** M1–M4 are run. Write ones the PR did not
   run, especially on the copy check and on the strictness of the
   height's rate.
6. **No `Crosses` became `Embedded`.** The census door shows 150 asks
   moved from Refused to Embedded and none back. Confirm it
   independently, on bodies the PR did not ask, including the
   bicylinder and `bisector_nodes`. Build a pair that should read
   `Crosses` near a node and check that it does.
7. **The §5 sweep.** The PR searched for straight-only readings of the
   other edge, and for typing that assumes one shared vertex. Find what
   it missed.

## Siblings

PRs 8044 (unparted-vertex), 8049 (sphere-corner), 8053
(torus-wall-corner) and 8050 (chart-image) are open and in fix passes.
Each of them touches `present_corner` or `reading`. Note conflicts; do
not resolve them.

## Out of scope

- The tangent lens (both ellipses shared). It stays refused; it is
  filed as its own design question.
- The `ruled_region_rows` 30-against-29 red, which is main's.
- The cross's ∪ refusing at `Interval` away from the nodes; the PR
  filed it.
