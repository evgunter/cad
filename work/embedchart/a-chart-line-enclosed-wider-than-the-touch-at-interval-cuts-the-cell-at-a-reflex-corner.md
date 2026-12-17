---
id: a-chart-line-enclosed-wider-than-the-touch-at-interval-cuts-the-cell-at-a-reflex-corner
kind: issue
title: At Interval a chart line through a reflex corner is enclosed about a hundred ulps wide, past the touch, so the cell beside the corner is cut by it and refused at every depth
status: closed
closed: 2026-12-14
pr: 9301
branch: embedchart/after-torus-carrier
opened: 2026-12-05
priority: P1
cost: M
---


## Finding

From `embedchart/reflex-present` (2026-12-05), which presents a cell
whose side holds a reflex corner's vertex (an open side,
`injective.rs`'s `Clip::open`). Its body rows
(`crates/sweep/tests/a_reflex_corner_on_a_cells_side.rs`) embed every
witness at `f64` and refuse at `Interval`, in all five poses, exactly
the ops that hold the reflex corner: the coaxial seam's `A ∪ B` and
`B − A` (two tori), the bar's and the vertex-on-the-face's `T ∪ P` and
`T − P` (a plane and a torus): 30 rows, `Refused(Uncertified,
Departure)` across a shared edge; `∩` and `P − T` embed. Main refuses
the same 30. Only the coaxial seam's is traced (below); the bar's and
the vertex-on-the-face's are pinned under the same cause untraced.

**Traced** (the coaxial seam, `A ∪ B` as built, `TMP_TR` on
`embedchart/reflex-present-measure`): `B`'s torus `4v3`, reflex vertex
`7v1` at `(π/4, −0.5236)`; the meridian `u = π/4` (edge `[6]`, the face
on `u > π/4`, its edge running up from the vertex) and the shared
parallel `v = −0.5236` (edge `[7]`, the face below it, over
`u ∈ [0, π/4]`). The cell `u ∈ (0.7850146682004775, 0.785398163397449)`,
`v ∈ (−0.524621429456624, −0.521553467880852)` is the quadrant below the
parallel and left of the meridian, which the face fills: the corner is
at its `(XHi, YHi)` corner.

- At `f64` the meridian is stored `0.7853981633974483`, within
  `few_ulps` of the cell's side: the touch reads the cell outside it,
  so only the parallel clips, and the cell is presented.
- At `Interval` the meridian's line is the enclosure
  `[0.7853981633974425, 0.7853981633974539]`, `1.14e-14` wide: about
  103 ulps at `π/4`, some fifty either side of its centre. The
  cell's side `0.785398163397449` lies inside it, so the cell reaches
  `6.5e-15` past the line's near bound onto its face side: no touch.
  The line clips (`XLo`), the rectangle becomes the sliver
  `(0.7853981633974425, 0.785398163397449)`, and its edges, which run
  up from the vertex, do not cover that side: `Local` at
  `sides_are_the_faces`, at every depth, since the grid's side stays
  in the enclosure.

**The question.** The touch is a `few_ulps` concession; the enclosure's
width is the lane scalar's. Reading the line as touching where the
cell's side lies inside its enclosure would drop face points up to
that width, a concession wider than the module's seven. A cell side
that falls inside a line's enclosure is not narrowed by splitting, so
the refusal is at every depth. Which reading is right (a concession
stated at the enclosure's width, or a presentation that keeps the whole
cell where the clip's edges do not reach its rectangle) is open.

**Reproducer:** `sweep::all a_reflex_corner_on_a_cells_side::the_coaxial_seam_refuses_at_interval`.

## Note from the grid-on-line design pair (2026-12-05)

A candidate for this row, not built: read the open side at the line's
**outward** bound ("O"), and cut at the same bound. It drops nothing,
because the rectangle's side is already moved to that bound. One
designer notes that O answers this row's "keep the whole cell" option
for an enclosure of any width. Neither the 0.7/0.9 seam nor the π/4
seam moved at `Interval` under O alone. The refusing cell there has the
π/4 enclosure 6.4e-15 outside the cell, and a window end 4e-13 off a
stored v-line. Probe: `embedchart/design-gridline-B` (`PROBE_OUTWARD`).

## Re-measured after `embedchart/grid-on-line` (2026-12-05)

The vertex on the face's `Interval` rows were not this row's: traced on
main, the torus's window starts at `u = −4.04e-14` (the slack), the
refusing cell's side lies `3.9e-14` short of the reflex corner's line
`π/2`, and that line is enclosed `1.7e-15` wide, within the touch. With
the whole-turn window and the corner cut they embed, but the mirrored
`T ∪ P` and `T − P`, which stay pinned here. Their deepest pair: a torus
cell on the corner line's non-face side, cut at the line's face-side
bound, so that it holds the whole enclosure, `1.76e-14` wide
(`[4.712388980384681, 4.7123889803846986]`, past the touch); zero
`None`, the meridian's plane `None`/`None`, the graph `None`/`Negative`. The coaxial seam's and the
bar's `Interval` rows are unchanged.

## Re-measured and traced on main (`embedchart/reflex-corner-few-ulps`, 2026-12-06)

Main `a1e38e0f`, `embedchart/reflex-corner-few-ulps-measure` (`TMP_TR`,
`TMP_PC`), dev opt-level 1. Still refusing: the coaxial seam's 10, the
bar's 10, the mirrored vertex-on-the-face's 2 (22 of the 30; the other
8 embed since `grid-on-line`). Census door at `Interval`: coaxial seam
8/10, bar 8/18, vertex on the face 0/18.

**Traced.** The refusing cell is corner_cut's **non-face half**: cut at
the line's face-side bound, it holds the line's whole enclosure. The
coaxial seam's `A ∪ B` as built: torus `4v3`,
`u ∈ (0.7850146682004804, 0.7853981633974518)`,
`v ∈ (−0.5246214294567257, −0.521553467880954)`; the meridian `[6]`
enclosed `[0.7853981633974446, 0.7853981633974518]` (about 65 ulps,
`few_ulps` 1.78e-15), the cell's side at its high bound. Past the
touch, it clips `XLo`: the rectangle is the enclosure itself, the
parallel `[7]` clips `YHi`, and the meridian's edge, running up from
`7v1`, does not cover the sliver's side: `Local` at
`sides_are_the_faces`. `B − A` is the same on `3v1`; the bar's at
`u = 3π` on `5v3`. The mirrored vertex on the face also fails on the
**face** half: its line `[7.853981633974474, 7.853981633974493]` lies
wholly outside the cell, but about 21 ulps out, past `on_cell_side`'s
`few_ulps` bound, so the open side is refused.

**Option 2 moves nothing.** Reading an open side with no bound past
the cell where the line lies wholly at or outside it (sound by
`rect_corners`' own argument; `PROBE_O` on the measure branch) leaves
every pin unchanged, the mirrored vertex-on-the-face pair included:
its non-face half refuses still.

**The non-face half waits on a design ruling**, which two designers
are weighing (`briefs/design-interval-reflex-line.md` on
`embedchart/briefs`): a concession at the enclosure's width (read the
touch at its far bound, or cut at both bounds and read the sliver), a
line exact at a stored coordinate, or a refusal with its own reason.
A's companion cause (no separator where a partner lies in the
meridian's plane,
`work/embed/a-plane-face-in-a-torus-meridians-plane-has-no-separator-but-the-torus-carrier.md`)
may meet this row's `f64` reading where the seam's end cap lies in the
meridian's plane.

## Design ruling (2026-12-06, two Opus designers, converged)

The cause is not the enclosure's width. A cell holding a reflex corner already has a designed reading: the carrier arm, which signs the partner by the reflex face's own surface equation (`sides_are_the_faces`' doc). For a torus it fails only because `implicit_of` has no Torus arm. `corner_cut` is a shortcut that cannot place a line known only to ~65 ulps, and no cut fixes that.

- **Adopted:** a ring-torus arm in `implicit_of`, built under EMBED's row `a-plane-face-in-a-torus-meridians-plane-has-no-separator-but-the-torus-carrier`. It adds no concession and no DESIGN.md change.
- **Reach:** designer A's probe (`PROBE_TORUS`, `embedchart/design-interval-reflex-A` @ 9df12d3c0) turns 32 of this row's 32 refusals: all 30 coaxial and off-grid seam rows, plus both mirrored vertex-on-face rows. It also turns 2 mirrored bar rows, and row A's box edge goes from 8/78 to 0/78.
- **The bar's other 8 Interval refusals are grid-off-line**, not this row's cause: a torus cell side lies ~1e-13 to 1e-12 past v = π/2, against an enclosure ~1.6e-14 wide. Re-pin them to that class when this row closes.
- **Rejected:**
  - Option 1, a touch at the enclosure's far bound: 0/42 alone. Recast in metres and landed with option 2 it reaches 32/42, but it is an eighth concession and reverses the posed touch's "no wider". It stays recorded as the fallback only if the carrier is never built.
  - Option 2, the face-side open-side read: 0/42 alone.
  - Option 3, cut at both bounds: no better than option 1.
  - Option 4, an exact stored coordinate: contradicts DESIGN `[scalars]`, since a meridian has a closed form, and does not reach posed or intersection lines.
  - Option 5, a named refusal: kept only for reflex faces with no carrier.

Parked on the EMBED row. When it lands, re-measure this row's 32 and close it or re-scope it.

## 2026-12-10 — under the per-cell depth floor (EMBEDCONE, PR 8930)

Evidence only. With the walk's depth floor read per cell on area
(`topo::clearance::below_floor`), the coaxial seam's ops at `Interval`
no longer refuse on their two tori. They refuse
`Uncertified { Departure }` on a plane and a torus across an edge
(`14v1` for `A ∪ B`, `13v1` for `B − A`) in every pose, swept `π/4`,
`0.7` and `0.9` (hosted probe 48693466918). The refusal this row traces is not
the one met first now, and that one is untraced. PR 8930 re-pins
`a_reflex_corner_on_a_cells_side.rs`.

At ε `1e-6` under the per-cell floor, the coaxial seam's `A ∪ B` at `Interval` refuses first as `Sliver { self_intersection_gap }` on a plane and a torus. That holds in every pose, swept `π/4`, `0.7` and `0.9` (hosted probe 48721844040). Its `B − A` still reads the departure there. PR 8930 pins both.

## 2026-12-13: the torus carrier landed (PR 8652), from EMBED

PR 8652 embeds the coaxial seam (π/4, 0.7, 0.9) at `Interval` in all 30 poses at the default ε and 1e-6, and at 1e-12 only `A ∪ B` as built and on non-dyadic coordinates; the rest refuse on a plane and a torus. The finding's reading of the chart line is untouched by that PR, so what remains is the 1e-12 residue.

## Closed (2026-12-14, lane `embedchart/after-torus-carrier`)

The carrier answers this row as its 2026-12-06 ruling designed. What
remains is the carrier's own margin at 1e-12, and the bar's pins belong
to another cause. Both are re-homed. Measured on main `98ddaa2650`,
with probes `TMP_B` (each floor refusal traced with the carrier arm's
reading) on `embedchart/after-torus-carrier-measure` @ `50d3ee6595`,
dev opt-level 1.

- **At the default ε and 1e-6**, all 32 of the refusals the ruling
  counted embed: the coaxial seam's 30 and the mirrored vertex on the
  face's 2. `a_reflex_corner_on_a_cells_side.rs` is green at the
  default ε, 1e-6 and 1e-12 against its pins.
- **The 1e-12 residue is not this row's reading.** At 1e-12, 24 of
  the seam's 30 refuse, as do the mirrored vertex on the face's 2 and
  the mirrored notched half donut's `T − P`. Each refuses at the floor
  on a torus cell whose side lies inside the corner line's enclosure,
  for example `u ∈ (0.7853974143833924, 0.785398163397449)` against
  `[0.7853981633974446, 0.7853981633974518]`. That is this row's
  reading. It is unpresented at every ε, and the ruling keeps it so:
  `corner_cut`'s enclosure gate (`crates/topo/src/injective.rs:3595`,
  38502a0886) halves a cell whose line is wider than the touch, by
  design. What fails at 1e-12 is the carrier that reads this cell's
  partner. Its value on the plane's shared curve is enclosed
  ±1.22e-12 to ±9.75e-12, against a band zero of 1e-12, so
  `is_zero` (`:2372`) refuses `sign_on`'s `Zero::Curve` arm (`:17311`).
  At the default ε the band zero is 1e-9, and the same arm parts the
  pair. So the cause is neither `corner_cut` nor the walk's ε (its
  depth floor is per cell on area). It is the carrier's band reading:
  EMBED's, filed as
  `work/embed/the-torus-carriers-value-on-a-planes-shared-curve-is-enclosed-past-the-band-at-1e-12.md`
  (P2).
- **The bar's `Interval` refusals** (`T ∪ P` and `T − P`, all five
  poses, at every ε) are not this row's: the ruling said so. Traced,
  each is a torus cell 1.42e-13 off `π/2`, unpresented, against a plane
  presented as a curve read past and run on along the next edge. The
  carrier reads that curve as zero (±3.4e-12 against 1e-9), but its arm
  reads no past or run-on curve (`:17295`, `:17311`). The notched half
  donut's unmirrored `T − P` refuses the same way. Re-homed, as the
  ruling asked, to
  `work/embedchart/a-plane-curve-read-past-its-shared-edge-beside-an-unpresented-reflex-corner-cell-is-read-by-no-separator.md`
  (P2). The test docs that name this row
  (`a_reflex_corner_on_a_cells_side.rs`'s `at_interval`) are re-pointed
  by the lane that moves those pins. This PR is tracker-only.
