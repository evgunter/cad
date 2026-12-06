---
id: zero-of-reads-local-where-a-shared-vertex-is-the-corner-of-no-one-clip-pair
kind: issue
title: present_chart_in reads Local at the end of a clip's edge: the clip's edges run on past their ends do not cover the cell's side, so a cell at or past that end refuses at every depth
status: closed
closed: 2026-12-05
pr: 8275
opened: 2026-11-21
priority: P0
cost: M
---


## Finding

From EMBED's per-solid census trace (lane `embed/trace-cone-torus`,
2026-11-21), main `c2a0c41f40` with the gate and its trace switches
(`embed/trace-cone-torus-measure`).

`zero_of` (`crates/topo/src/injective.rs`), in the arm with no zero
side and one loose shared vertex, counts the corners of two clips on
different axes holding the vertex and refuses `Local` unless there is
exactly one (`match corners.as_slice()`, `_ => Local`).

One traced row ends there at depth 40,
`germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc`:
torus `3v1` against torus `4v3` across `11v3`. `4v3`'s cell at
`u ∈ (π/4, π/4 + 1.5e-3)`, `v ∈ (5.9518, 5.9641)`, holding the shared
vertex `8v1`, is `Local` at that arm; `3v1` is presented by a side
(`Zero::Side(YHi)`).

**Unchecked:** whether the count is zero (the shared edge is not a clip
of the cell, so its end is no corner) or two. The diagnostic print sits
on the other arm. A cell that holds a shared vertex the shared edge ends
at, with that edge not a clip, is the shape to test first.

## Count

1 test (torus/torus). A valid body, built at its closed form.

**Reproducer:** `sweep::all germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc`
(1.3 s).

## A candidate second instance, cylinder against torus (EMBED collinear-cover lane, 2026-11-22)

`sweep::all germ_plane_torus_chord::tangs_tube_on_a_latitude_builds_its_true_body`
(the census's cylinder/torus bucket) runs out of depth with `zero_of`
refusing `Local` on its torus cell, on `embed/collinear-cover-measure`
with the gate and the trace: cylinder `3v1` against torus `9v3` across
`6v3`, the shared cell holding vertex `8v1`. At depth 40 the cylinder's
cell `u ∈ (0, 1.53e-3)`, `v ∈ (−1, −0.992)` is presented by a side
(`Zero::Side(YLo)`); the torus's cell `u ∈ (0, 3.07e-3)`,
`v ∈ (0.78540, 0.79153)` is refused by `zero_of` and then presented by
`partial_zero` as `Zero::Past(YLo)`; and the separators read
`planes = (Positive, Positive)`, `graph = (Positive, None)`, which
certifies nothing.

**Not told apart:** whether the torus cell would be signed had
`zero_of` read its side (this row's cause), or whether `departure`
signs no `Past` side here whatever `zero_of` reads. The row was
assigned to the rim bucket of
`vacuous-reads-a-cell-at-a-corner-local-at-every-depth` by family and
is unchanged by that row's joint reading.

## Census tests the cylinder fix leaves at zero_of (EMBED lane `embed/iso-end`, 2026-11-22)

In these 2 the refusing pair's partner exits at `zero_of`'s loose-vertex arm (the shared vertex is the corner of no one clip pair).

Measured on `embed/iso-end-measure2` (`origin/embed/gate-measure` @ `ebb2e6f8e` plus `embed/iso-end`'s diff), where each refusal is the same pair, test by test, as on the trace run that named the exits (`embed/iso-end-measure` @ `030c75763`, `CV_TRACE`).

- `sweep::all a_minted_vertex_on_a_curved_face::a_wedge_on_the_ruling_answers_every_op_in_both_slots`
- `sweep::all parallel_cylinder_join::a_seam_lying_on_the_other_wall_joins_along_the_carried_ruling`

## After embed/clip-vertex: the arm is gone, the row still refuses (EMBED, lane embed/clip-vertex, 2026-11-22)

`zero_of`'s arm no longer refuses where the corner count is not one: a
lone loose vertex on one clip is that clip's side through it, and any
other names no zero. Measured on `embed/clip-vertex-measure` (main
`b99f71c3d`, the gate logging and passing):

- `germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc`:
  8 asks, 3 refused, before and after. Its `zero_of` `Local` exits fall
  2,543 to 2,198, all now `zero_of`'s last arm (more zero sides than a
  corner has); its 1,554 `present_chart` exits are unchanged. Which of
  the two is the refusing cell's exit now is not traced.
- `germ_plane_torus_chord::tangs_tube_on_a_latitude_builds_its_true_body`
  (the candidate second instance): 20 asks, 3 refused, before and
  after; `zero_of` exits 1,634 to 224. The torus cell is presented
  `Past(YLo)` as before and the conic's plane reads both faces
  `Positive`, so the question the collinear-cover lane left open is
  answered on one side: reading the vertex does not sign the pair. Both
  faces leave the circle's plane to one side, and the graph separator
  does not read a side past the shared cell.

## Re-measured: no refusal reaches `zero_of`; the exit is the cover check at a clip's end (EMBEDCHART, 2026-12-02)

On main (`6bc8d9a623`, `embedchart/remeasure-main-a` `2bad554b95`) and on stuck-typing's head (`e8d3e2cd5f`, `embedchart/remeasure-stuck-a` `11051d7971`), alike: `tangs_tube_on_a_latitude` and `a_wedge_on_the_ruling…` hold. `germ_circle_torus::a_coaxial_seam…` refuses 3 of 8 asks: one torus `Of(Side)`, the other `Local` at `present_chart_in`'s `!sides_are_the_faces(..)` return, depth 40, in the cell at `u = π/4`, the end of its clip's edge. `parallel_cylinder_join::a_seam_lying_on_the_other_wall…` refuses 6 of 28: the cylinder `Local` at the same return, against a cylinder `Of(Past)` or a plane `Structural` at `beside_curve`'s unread-corner arm. No trace on either tree shows a `Local` from `zero_of`.

**The row is re-scoped (title changed, id kept) to that return**: a clip's edges, run on past their ends, do not cover the cell's side, so a cell at or beyond the end of a clip's edge reads `Local` at every depth. It is the same exit as the corner shape of `vacuous-reads-a-cell-at-a-corner-local-at-every-depth`, the lone clip's end and the iso-end pair of `a-shared-vertex-the-chart-holds-on-one-clip-only-reads-no-zero`, and the 12 cylinder partners of `departure-reads-no-curved-corner-off-its-shared-edge` (`embedchart/remeasure-main-b`); one unit takes them all: `embedchart/clip-end-cover`.

## Traced, and the half that is fixed (EMBEDCHART, `embedchart/clip-end-cover`, 2026-12-02)

Every witness's refusing cell was printed at the return, with each
clip's edges, their ranges, the run-on and the corner's other edges
(`embedchart/clip-end-cover-measure`, `TMP_CE`). Two shapes, and in
both the clip the check refuses is one the cell should never have
taken: **a line whose edge meets the cell only at its end**, so the
line bounds none of the cell, was clipped and asked to cover the side.

- **A convex corner, the cell past one edge's end** (outside the face):
  `parallel_cylinder_join::a_seam_lying_on_the_other_wall…` (4 of its
  6 refusals: cylinder `4v1`, corner `(π, 0.5)`, the ruling `u = π`
  over `v ∈ [0, 0.5]`, the cell `v ∈ (0.5, 0.504)` above it, the arc
  `v = 0.5` touching it from outside), the lone clip's end beside a
  seam (`wedge_through_a_full_turn_collar::every_wedge…`, 18 of 293),
  and the two halves of one cylinder
  (`emit_union_seam_rank`, both faces `Local`). The ruling's face side
  made the cell "inside", so `vacuous` was never asked, and the ruling
  was clipped and did not cover. **Fixed**: an edge bounds a cell, or
  has it on its face side, only where it reaches the cell's span along
  its line (`meets`); the cell is then read `Vacuous` by the arc.
- **A reflex corner whose vertex lies on the cell's side** (the cell
  inside the face, which fills it): `germ_circle_torus::a_coaxial_seam…`
  (torus `4v3`, vertex at `(π/4, −0.5236)` on the cell's `XLo` side),
  the three `germ_plane_torus_chord` corner tests (the bar's vertex at
  `(0, 2.73008)`, the seam continuing past it; the box edge's and the
  one-face torus's at `u = π/2`), and the other 2 of
  `a_seam_lying_on_the_other_wall`'s 6 (cylinder `4v3`, vertex
  `(3.7245062, 0.5)` on the cell's top side). The line leaving the
  vertex away from the cell (the coaxial seam's `v = −0.5236`, the
  bar's parallel `v = 2.73008`) was clipped though its edge meets the
  cell only at the vertex: **fixed**, it is no longer taken. What is
  left is the other line, the one the cell's side lies on: its edge
  covers the side only on one side of the vertex, as the face goes on
  across the line past it, outside the cell. `Local` is still returned
  there, at every depth, and that is now this row's exit.

**What is left: a design question.** For a cell whose side holds a
reflex corner's vertex, the face fills the cell, so the cell itself is
a sound presentation, with no side there (it cuts nothing). But no
zero names the vertex then: it lies mid-side, the shared edge leaves
it away from the cell, and `zero_of`'s side through a vertex
(`Zero::Through`) is read only where the pair shares no edge in reach
and the side is a straight line's (the torus's `u = π/4` is a
meridian circle). So presenting the cell turns the exit into a
presented pair no separator parts (measured on a build that presented
it: the coaxial seam's, the bar's, the box edge's and the one-face
torus's pairs all then stop at `split:unparted`, depth 40). Whether to present it, and with
what zero, is the question; the unit leaves `Local` in place.

**The rounding of the end** is a third case, met twice: the box edge's
cells whose grid side is `1.5707963267948963`, two ulps short of the
vertex's `π/2`, straddle the reflex corner by those ulps (the
documented reflex refusal, at every depth); and the wedge union
turned at `Interval`, where an arc's end enclosure reaches `6e-15`
into the cell past it
(`a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it`).

## The convex half landed; the reflex corner stays (EMBEDCHART, 2026-12-03)

PR 8046 (`embedchart/clip-end-cover`, merged at head `4e63deded7`) covers the cell's side by the clip's edges run on through their joints, so a cell at or past a convex end now presents.

What stays open is the reflex corner: whether to keep it `Local` or to present the cell there. The implementer raised this question. The orchestrator treats it as follow-up work on this row, not as a design fork.

Filed against PR 8046 and still open: `meets`' slack is taken after a whole-turn shift, so a range stored near 2π is short of its end by about 1e-14 at a cell near 0 (the bore/wedge `Interval` pose). The issue records the mechanism and why it was not fixed in the unit.

## The reflex atom landed; closed (EMBEDCHART, 2026-12-05)

PR 8275 (`embedchart/reflex-present`, merged at head `d902999420`)
presents a cell whose side holds a reflex corner's vertex as the whole
cell (`Clip::open`), its open side carrying only `Past` or `Through`.
The side is read one-sided (`on_cell_side`). What stays is carried by
two rows: a line a rounding of the grid inside the cell
(`a-chart-line-a-rounding-of-the-grid-inside-a-cell-at-a-reflex-corner-is-never-its-side`)
and V strictly inside the cell
(`a-cell-with-a-reflex-vertex-strictly-inside-is-cut-at-the-vertexs-line`),
weighed together by a design pair from 2026-12-05.
