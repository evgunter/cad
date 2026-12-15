---
id: a-cell-a-few-ulps-short-of-a-shared-edges-line-reads-its-end-with-no-zero
kind: issue
title: A cell a few ulps short of the line a shared edge lies on, cut by a clip through the edge's end, is presented with no zero: the end lies at the rectangle's corner and no zero names it
status: closed
closed: 2026-12-14
pr: 9301
branch: embedchart/after-torus-carrier
opened: 2026-12-05
priority: P1
cost: M
---


## Finding

From the trace of `embedchart/reflex-present` (2026-12-05), its
measurement branch `embedchart/reflex-present-measure` (`TMP_GATE`,
`TMP_TR`, `TMP_TR2`). Once a cell whose side holds a reflex corner's
vertex is presented (that unit), the box edge
(`sweep::all germ_plane_torus_chord::a_box_edge_piercing_a_one_face_torus_builds_its_true_body`)
still refuses 6 of 60 asks through the census door (27 before), two
pairs: torus `7v3` against plane `10v1` across `17v1`, and torus `10v7`
against plane `11v3` across `25v1` (the same body under another op),
`Uncertified`, `Departure`, at the depth floor.

**The deepest cell, traced.** The torus's shared edge `17v1` is the
meridian circle `u = π/2` (stored `1.5707963267948966`), over
`v ∈ [π, 4.261362168588427]`, the face on its `u > π/2` side, ending at
vertex `13v1` = `(π/2, 4.26136…)`. The parallel `19v1`, `v = 4.26136…`
over `u ∈ [0, π/2]`, the face above it, ends there too: `13v1` is a
reflex corner (the face lacks the quadrant `u < π/2, v < 4.26136`).
The dyadic grid never puts a cell side on `π/2`: the refusing cell is
`u ∈ (1.567728365219125, 1.5707963267948963)`, two ulps short,
`v ∈ (4.258330667170542, 4.2706025134736265)`.

- `present_chart_in` reads the meridian as a line the cell lies outside
  of (the touch: the cell reaches no more than `few_ulps` past it onto
  its face side) and clips only the parallel: the rectangle is
  `u ∈ (1.5677…, 1.5707963267948963)`, `v ∈ (4.261362168588427, 4.2706…)`,
  a sound presentation of the face's part (the cell above the
  parallel).
- Its zero is `None`: no clip holds a shared edge, and `13v1`, the
  shared edge's end, is not in `near_vertices` (the shared cell is the
  edge), so `zero_of`'s loose-vertex rule never sees it. Yet `13v1` lies
  at the rectangle's `(XHi, YLo)` corner, two ulps off.
- The plane partner is presented `Curve(YLo)`. The separators: the
  meridian's plane reads both faces `None` (on the torus, its value over
  a rectangle holding `13v1` within two ulps is not one sign, and no zero
  is named for a derivative to read); the graph reads the torus `None`,
  the plane `Negative`.

At every depth the cell keeps its side two ulps short of `π/2`, so the
pair is split to the floor.

**The shape.** A shared edge's end on a rectangle's corner made by a
clip and the cell's own side, the shared edge leaving the corner away
from the rectangle, its line lying outside the cell by the touch. It is
not the open side of `embedchart/reflex-present` (the meridian is no
clip of this cell: the cell is on its non-face side), so a zero for it
is a reading of its own: a corner point at the shared edge's end on a
side the touch put at the line, read where the partner's zero is the
shared edge.

**Reproducer:** the census door on `embedchart/reflex-present-measure`,
`TMP_GATE=1 TMP_TR2=1`, the box edge row (1.3 min, dev opt-level 1).

## Re-measured after `embedchart/grid-on-line` (2026-12-05)

The box edge's census door goes 24/78 → 8/78; the 8 are this row, on
the same two pairs (torus `7v3` against plane `10v1` across `17v1`, and
`10v7` against `11v3` across `25v1`). The window is now `u ∈ [π, 3π]`,
so the meridian `π/2` is read on its turn-shifted copy, enclosed
`[7.853981633974482, 7.853981633974484]`, and the walk cuts at its
face-side bound `7.853981633974484`. The deepest pair: the torus cell
`u ∈ (7.847845710822941, 7.853981633974484)`,
`v ∈ (4.250678993310055, 4.26295083961314)`, on the meridian's non-face
side, presented with zero `None`; the plane `Curve(YLo)`; the meridian's
plane reads `None`/`None`, the graph `None`/`Negative`: this row's
shape, its side now at the line's face-side bound rather than two ulps
short of it.

## Not reached by the opposite-quadrant corner (`embedchart/opposite-quadrant`, 2026-12-05)

That unit names a cell's corner its zero where a shared chart corner's
two lines touch the rectangle's sides and no clip holds the vertex
(`rect_corners`, read by `zero_of`'s third rule). It does not reach this
row, measured on its measure branch through the census door (8/78
before and after), for two reasons:
- the end `13v1` is not in `near_vertices` (the shared cell is the
  edge), and `rect_corners` reads only the shared vertices listed there;
- the parallel `19v1` is a clip holding `13v1`, and the meridian's
  enclosure lies inside the cell (its side at the line's face-side
  bound), which the one-sided touch does not read as the side.

The same unit's sweep found the shape's neighbour on a listed vertex: a
cell holding a shared vertex at its corner on one clip, the shared edge
leaving the corner away from the rectangle and on no clip, names no
zero either: `zero_of`'s side through the vertex needs no shared edge in
reach, and `rect_corners` needs no clip at the vertex. No witness was
traced to it.

## Re-measured and traced on main (`embedchart/reflex-corner-few-ulps`, 2026-12-06)

Main `a1e38e0f` (after PRs 8309, 8336, 8424, 8450, 8539, 8554), the
census door on `embedchart/reflex-corner-few-ulps-measure`, dev
opt-level 1: 6/60 through validate, 8/78 with the geometric door, the
same two pairs. The deepest cell is corner_cut's non-face half:
`u ∈ (7.847845710822941, 7.853981633974484)`, its side at the
meridian's face-side bound (the line `[7.853981633974482, 7.853981633974484]`,
two ulps wide, inside the cell), the meridian read outside by the
touch, the parallel clipping `YLo`, zero `None`.

**Naming the zero is necessary, not sufficient.** `PROBE_A` names the
shared edge's end `Point(XHi, YLo, 13v1)` (a two-sided touch, the line
lying inside the cell by its width): the census stays 8/78. The plane
face lies in the meridian's plane, so every separator through the
shared edge vanishes along the torus's line past `13v1` and reads the
torus `None`; the face-side cells at both ends of the arc (`Past`)
refuse at the same depth for the same cause. Parked on the separator,
filed on EMBED's slate:
`work/embed/a-plane-face-in-a-torus-meridians-plane-has-no-separator-but-the-torus-carrier.md`.
Once that lands, this row's zero (and whether it needs the two-sided
reading) is re-measured.

## 2026-12-13: the torus carrier landed (PR 8652), from EMBED

Its witness, `germ_plane_torus_chord::a_box_edge_piercing_a_one_face_torus_builds_its_true_body`, is embedded on bare main `c92f4d1355` without the torus carrier (which separator answers there is untraced), so this row no longer moves with PR 8652. Re-read whether the finding still has a body that reaches it.

## Closed (2026-12-14, lane `embedchart/after-torus-carrier`)

No body reaches the finding. Measured on main `98ddaa2650` with probes on
`embedchart/after-torus-carrier-measure` @ `50d3ee6595` (dev opt-level 1).

- **The witness embeds, with or without the carrier.** All 18 of the box
  edge's bodies (`h = −0.1, −0.3, −0.45`, six ops) read `Embedded`, and
  so do both census pairs
  (`crates/sweep/tests/germ_plane_torus_chord.rs:733`, green at the
  default ε, 1e-6 and 1e-12). With `implicit_of`'s torus arm switched
  off (`TMP_NOTORUS`) the 18 still read `Embedded`, so the pairs no
  longer need the separator this row was parked on.
- **The reading still happens, and costs nothing.** `zero_of`
  (`crates/topo/src/injective.rs:6957`) still names `Zero::None` for a
  cell whose shared edge's end sits at the rectangle's corner with no
  near vertex listed. `rect_corners` (`:6854`) reads only
  `near_vertices` (`:6861`). The probe `TMP_A` reported such cells on
  the box edge (20, at coarse depths, the end at a corner within the
  line's enclosure) and on the four reflex-corner witnesses of
  `a_reflex_corner_on_a_cells_side.rs` (185; 32 of them within the
  one-sided touch). Each of those bodies holds its pin: the cells are
  parted below or by another separator. A `None` zero never forges a
  reading (`zero_of`'s doc, "A loose vertex adds a zero and never
  forbids one"), so naming it would add liveness only, and no body
  refuses for want of it.
- **Every refusal that remains in those files exits elsewhere.** Traced
  at the depth floor, each is a torus cell beside a reflex corner that
  is unpresented (`Local(None)` at `sides_are_the_faces`, `:5761`), not
  one presented with no zero. Those refusals are re-homed by
  `a-chart-line-enclosed-wider-than-the-touch-at-interval-cuts-the-cell-at-a-reflex-corner`'s
  close.
- **A face with no carrier** (spindle, NURBS, `Approx`: `implicit_of`
  returns `None`, `:17505`) is where a corner like this one has no
  reading. That is already filed as
  `work/embedsmooth/a-reflex-corner-of-a-face-with-no-implicit-carrier-has-no-reading.md`,
  whose title still lists the torus, which PR 8652 now carries. No
  witness of this row's exact shape on such a face is known.
