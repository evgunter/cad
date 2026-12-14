---
id: a-corner-of-two-spline-rows-at-a-trim-crossing-is-read-but-presented-at-no-depth
kind: issue
title: The C-prism's reflex inner corner on its spline face, where two General rows meet, is given a reading but presented at no depth, so the pair splits to the depth floor
status: closed
opened: 2026-12-09
priority: P0
cost: M
refs: [a-spline-chart-image-bounding-a-trimmed-spline-face-is-presented-by-no-departure-arm]
branch: embedsmooth/iso-mint
pr: 8898
closed: 2026-12-12
---


## Finding

Found by lane `embedsmooth/spline-image` (2026-12-09), measuring the
at-rest gate (`topo::clearance::embedded`, at `f64`, band
`Band::linear(Tol::witness())`, default depth, 65 536 pairs) on
`a_foreign_carrier_splits_at_each_c0_knot::a_trim_crossing_the_knot_line_four_times_imports_in_three_pieces`
(step-import, `c_prism.step`), with spline rows read as `Form::Row`
and the spline chart's line corner read (the PR closing
`a-spline-chart-image-bounding-a-trimmed-spline-face-is-presented-by-no-departure-arm`).

Before that PR it refused at once, `Uncertified { a: FaceKey(8v1),
b: FaceKey(11v1), shared: Edge(EdgeKey(17v1)), arm: Departure }`, the
spline face 11 `Structural` at vertex 11 (an iso line's corner with
its trim row). After it, that corner is read and the walk runs on to
`Uncertified { a: FaceKey(1v1), b: FaceKey(4v1), shared:
Edge(EdgeKey(22v1)), arm: Departure }` at the depth floor (receipt:
7 775 splits, 5 742 discharged, 203 certified, 2 081 abandoned; the
ask now takes about twice as long).

Face 1 is a top piece of the paraboloid, face 4 a side plane; they
share the trim edge 22, a `General` row on face 1. At vertex 12 (the
C's inner reflex corner, at chart (0.25, 0.25), where the inner walls
`x = 0.5` and `y = 0.25` meet; first read here as a trim crossing of
the knot line, which it is not), face 1's corner is edge 22 (shared)
and edge 26 (curved on face 1's chart, not shared). `corner_of` makes
the corner and `reading_in` gives it `Reading::Curve`, but the
presentation answers `Err(Local)` in every cell that holds vertex 12,
down to cells `2⁻¹⁰` wide, while the plane presents its row; so the
pair splits to the depth floor. Which step of the curve corner
(`present_corner`, `graph_read` with `curve_onward` or `leaves_curve`)
answers `Local` is not yet traced.

## What is needed

Trace the curve corner at vertex 12 on face 1 to the step that answers
`Local`; read it, or type it `Structural` so the pair refuses at once
rather than at the floor.

## Traced (lane `embedsmooth/spline-corners`, 2026-12-09)

Measured on main + orchestrator with probes in `present_corner`,
`present_curved`'s per-axis refusal, every `None` of `graph_read` and
every `Local` of `curve_onward` (`crates/topo/src/injective.rs`),
asking the gate of `c_prism` at rest.

**The two edges.** At vertex 12 face 1's corner is edge 22 (index 2,
shared with face 4) and edge 26 (index 4); both are `General` rows
with no `Use::iso`, and both are coordinate lines of face 1's chart to
within ulps: edge 22 runs from `(0.25, 0.25)` to `(0.25, 0.75)` (its
`u` in `[0.25, 0.25 + 1.2e-14]`), the C's inner wall `x = 0.5`;
edge 26 from `(0.5, 0.25)` to `(0.25, 0.25)` (its `v` in
`[0.25 − 3e-17, 0.25 + 4.8e-15]`), the inner wall `y = 0.25`, up to
the knot line. The corner is a right angle. Both orientations of it
are read (`read = 2, other = 4` and the reverse), each
`Reading::Curve`, since `straight` sees no iso on either.

**Where `Local` is born.** In every cell holding vertex 12, from depth
1 to the floor, `present_curved` refuses both axes:

- over the axis the read curve does not advance on (`U` for edge 22),
  `graph_read`'s `monotone_run` gives `None`: the read edge is no
  graph over it. Expected.
- over the axis it does advance on (`V` for edge 22), the run gets to
  the corner arms. A `General` row has no form past its span
  (`extends_past_span` false), so `Through::stops` is set, and a
  curved other edge with `stops` is read only as one run
  (`graph_read`: `leaves == Some(Leaves::Face) && !th.stops` is the
  one gate to the reading alone; the doc of `graph`: "a curved `O`
  decided onto the face's side is read as one run, not alone"). The
  run is `curve_onward`, whose advance check refuses: edge 26 holds
  `v` to within ulps, so its advance along `V` is undecided
  (`curve_onward`, the advance loop's `_ => return Err(Local)`,
  `graph_read`'s `Err(Unpresented::Local) => return None` after it).
  In 10 of 271 cells it refuses earlier, at `graph_beside`.

So the corner is read only as one run through a right angle, which no
axis holds as a graph, at any depth; it is typed `Local` because the
advance's lever (`speeds(rect_jet(..))`) is the cell's.

**Shared cause with the knot item: no.** In the coarse cells the
point-parameter refusal of `rate_box` (the knot item's cause) also
fires here, at the vertex's parameter; with it fixed the C-prism
reads the same verdict at the floor (7 745 splits). The floor is the
`stops` gate on a curved other edge.

## Options (the lane stopped here)

1. **Fold back past a curved other edge.** Extend the fold-back
   reading (`graph`'s doc, `stays_behind`) from a straight `O` to a
   curved one: `O` decided onto the face's side and its chart image
   over its span in the closed half behind the vertex's column, `R`
   stopping at that column. The argument is the straight fold-back's.
   Here `O`'s `v` straddles the vertex's column by ulps, so "behind"
   needs a concession of the band's width (as `on_vertex` takes),
   not the straight case's exact zero step. Cost M; a new soundness
   argument in `present_curved`'s corner doc; changes no ratified
   text.
2. **Read a row within the band of a coordinate line as that line.**
   Give `Use::iso` to a `General`/`Fitted` row whose chart box over its
   span holds one coordinate within a band-sized concession, so the
   corner takes `Reading::Line` (two coordinate lines on a spline
   chart, read since PR 8822). Cost M–L; touches the lift
   (`crates/topo/src/clearance.rs`) and every reading that trusts
   `iso`, with a concession argument for "on the line" each relies on.
3. **Mint the iso at import.** The C's inner walls are planes `x = c`,
   `y = c` and the chart is affine in `x` and `y`, so the section's
   image is exactly a coordinate line; the importer's pcurve
   certification could state it as `IsoLine`. Narrow (exact cases
   only) and on step-import / PCERT ground.
4. **Type it `Structural`.** Make `curve_onward`'s undecided advance at
   the vertex's piece `Structural` where the other edge is curved and
   the read one `stops`, so the pair refuses at once. Cost S; the
   witness still refuses, only faster; the lever is the cell's, so it
   needs an argument that no smaller cell decides the advance.

## Resolved (lane `embedsmooth/iso-mint`, 2026-12-10)

Option 3, as the design weighing's round 2 put it (designer 1's R1,
item `an-imported-plane-wall-section-on-a-level-row-is-cut-into-a-general-intersection`):
the importer states a plane × spline-wall section that `level_row`
answers as the wall's iso, uncut. Every half-edge of `c_prism` then
carries an `IsoLine`, and three further steps make the gate read it:

- an all-iso face loop that is not its chart's four sides takes the
  trimmed quadrature lane (`crates/topo/src/props/quad_lane.rs`,
  `rectangle_patch`/`trim_rectangle` answer `None` for it), so the
  C's back measures its volume;
- `corner_cut` cuts a cell at a reflex chart corner on its side, not
  only strictly inside it (vertex 13);
- `zero_of` names the rectangle's corner where the one clip is a
  spline row and the pair shares no edge in the cell (vertex 12).

`c_prism` reads `Embedding::Embedded` at rest; the row is
`a_trim_crossing_the_knot_line_four_times_imports_in_three_pieces`.
