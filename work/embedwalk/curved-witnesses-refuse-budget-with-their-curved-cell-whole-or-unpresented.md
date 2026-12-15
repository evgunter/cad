---
id: curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented
kind: issue
title: Curved faces' cells beside crossing carriers still refuse Budget(Depth): the face fills the cell, the cell is clear of the boundary, or no presentation reads it
status: open
opened: 2026-12-10
priority: P1
refs: [the-support-test-reads-five-fixed-directions-and-misses-the-one-that-parts-a-curved-cell-from-its-partner, a-cylinder-cell-sags-past-a-gap-of-a-few-band-widths-at-the-depth-floor-where-its-radius-reads-the-gap, a-curved-faces-corner-cell-has-no-part-reading-with-nothing-held-out]
cost: M
---


## Finding

The witnesses of
`the-box-test-and-curved-faces-read-a-cells-carrier-where-its-faces-part-is-asked`
still refuse `Budget(Depth)` once a curved face's cell is read as its
face's part (`injective::chart_part_rects`,
`crates/topo/src/injective.rs:3708`, read by `parted_on_faces` at
`crates/topo/src/clearance.rs:5313`). The part is read where it can
be; on these witnesses it is not what holds the pair open.

## Measured (2026-12-10, `embedwalk/curved-part-probe-trace`, MEASUREMENT ONLY)

Hosted probe run 48638536048: the gate's ask logged and passed, and
every curved cell whose ball holds its face's boundary, or narrower
than `1e-6`, logged with what its part read. `whole` is a part whose
rectangles cover the cell; `unread` is a cell no presentation with
nothing held out reads (`present_chart` with no near edge or vertex,
`crates/topo/src/injective.rs:5195`, refusing).

| test (`sweep`) | refusing pair | the curved face's cells |
|---|---|---|
| `review_arm_vs_reach_probes::review_curved` | Cylinder `6v1` / Plane `9v1` | none logged: every cell is clear of its face's boundary, so the face is the whole cell |
| `reach_wall_chord_rows::a_vertex_on_a_curved_face_is_confirmed_by_its_trim` | Cylinder `3v1` / Plane `6v1` | none logged, as above |
| `a_box_along_a_fillets_line_arc_junction::a_box_along_an_inflection_ruling` | Cylinder `6v1` / Plane `10v5` | 578 logged, every one `whole`: the cell holding the ruling's two lines has their vertex `25v1` at its corner, so the face fills it. The gap is the concave wall's sag off `y = 1` (about `1e-7` at the plane part's end), not a part |
| `a_split_through_a_wrap_edges_vertex::a_boolean_through_a_strut_vertex_keeps_one_face_where_the_piece_goes_round` | Cylinder `2v1` / Plane `5v3` | 164 of `2v1`'s cells `unread` (three or four edges and one to three vertices in reach); 4 cut |
| `band_turn_overrun_fillet::the_sweep_builds_every_convex_overrun_at_the_probes_closed_forms` | Cylinder `5v3` / Plane `8v1` | `5v3`: 488 `unread`, 58 empty, 46 cut, 36 `whole` |
| `band_mixed_chain_across_a_cut::a_{chamfer,fillet}_band_crosses_a_posts_cut_as_one_face_at_interval` | Plane `1v1` / Cylinder `5v1` | `5v1`: 230 `whole` (two edges and their vertex), 16 empty, 12 `unread` |

The gate's asks on those six tests read the same verdicts with the
curved part as without it (runs 48632057940 → 48632079143, and main `33ba70962a` → PR 8923's head, 48641720505 → 48641732182). Only
`review_6020_seam_probes::review_6020_seam_poses` moved: 8 of 944 asks at
Plane `4v1` / Cylinder `7v1` and Cylinder `1v9` / Plane `4v1` went from
`Budget(Depth)` to `Uncertified { Departure }` at a vertex.

So three causes remain, none of them a part read whole where a smaller
one is presented:

1. **The face fills the cell** (`review_curved`, the trimmed vertex,
   the inflection ruling, the chain rows): the pair's true gap is
   smaller than the cell's curvature lets one support direction see.
2. **No presentation reads the cell** (the strut vertex, the fillet
   overrun): a curved cell with several edges and vertices in reach.
3. The 6020 seam's departure at a vertex, once parted at depth.

Each wants its own trace before a fix.

## Traced (2026-12-10, causes 1 and 2, `embedwalk/curved-witness-trace-probe`, MEASUREMENT ONLY)

Main `933083f6b6` with the gate's ask logged and passed (the hook of
`embedwalk/budget-remeasure-instrument`), and each distance-path pair
the depth floor refuses logged: both cells, the hulls the walk reads,
each of `support_separation`'s directions with its hull gap, the faces'
own extent along it (face points on a 21×21 grid, each kept where a
tiny cell about it does not read `Outside`, the extremes then refined
on a shrinking grid), the true gap (the nearest face points, refined
the same way), the pair rescaled about those points by `2^k`, the
depth about a cylinder side's axis, and `present_chart` with nothing
held out and with the cell's lone vertex held out, with the site of
each `Unpresented` made on the way. Hosted probe runs 48692027284,
48694107385 and 48695805320 (`sweep`, the four tests, default ε). The
gate's verdicts are main's: the four tests refuse `Budget(Depth)` at the
pairs this row names (`review_curved` also at the mirror pair Cylinder
`2v3` / Plane `7v1`, the same geometry).

No witness is a contact within the band. Every refusing pair is a
valid body's two faces at a positive gap, and every curved cell's hull
reads its carrier to rounding (`Hull::Chart` past the carrier's own
points by under `1e-15`). What holds each pair:

| witness | true gap | curved cell at the floor | best of the five directions (whole / part read exactly) | nearest-points direction | depth about the cylinder's axis | what parts it |
|---|---|---|---|---|---|---|
| `review_curved`, Cylinder `6v1` (`r = 0.05`) / Plane `9v1`, two asks | `6.54e-7`; `4.75e-6` | `Inside`, `du = 3.07e-3`, sag along its normal `5.9e-8`; `6.13e-3`, `2.4e-7` | `−2.14e-7 / −2.24e-7`; `−1.13e-6 / −1.14e-6` | `+3.42e-7`; `+4.31e-6` | the plane part is outside the radius: least radius `+7.8e-8` (face), its corners read only the greatest | a direction |
| trimmed vertex, Cylinder `3v1` (`R = 1`) / Plane `6v1` (the cube's corner, `δ = 20ε`) | `2.000e-8` | `Inside`, `du = 1.53e-3`, sag `2.94e-7` | `−2.40e-7 / −2.40e-7` | `−5.1e-7` | `R −` the part's farthest corner: `+2.000e-8` at the floor and at every rescale `2^4 … 2^-10` | depth: no direction at the floor |
| strut vertex, Cylinder `2v1` (`R = 1`) / Plane `5v3`, 12 asks | `6.66e-4` | the strut vertex `4v1` at its corner, `6.1e-3 × 3.9e-3`, the seam, the rim and the section in reach | along the plane's normal `−9.0e-10` or `+2.7e-11` by the offset, under the band either way; part = whole | `+6.66e-4` | the plane cell straddles the radius | a direction |
| fillet overrun, Cylinder `5v3` (`R = 0.1`) / Plane `8v1`, 2 asks | `2.63e-4` | `Undecided`, `du = 2.45e-2`, the face's part is the cell's side `u = 2π` and a sliver at the vertex `19v5`: `1.2e-10` thick along the normal against the cell's `7.5e-6` | `−3.20e-5 / +1.69e-4` (`axA`; `ctr +6.3e-5`) | `−2.79e-3` whole, `+2.63e-4` part | the plane cell straddles the radius | the part |

**Cause 1, "the face fills the cell", is one witness of two.** On
`review_curved` the curved cell's sag (`5.9e-8`, `2.4e-7`) is a tenth of
the gap or less, and its hull and the plane's part are what the faces
are. The pair at the floor is parted along the direction between the
faces' nearest points (`+3.4e-7`, `+4.3e-6`), and the five directions
miss it: the cylinder's normal at the cell's centre is `6.4e-3 rad` off
its normal at the nearest point, and over the cells' `1.5e-4` that
costs more than the gap. The same pair recentred on its nearest points
at the floor's size parts along that normal (`+2.5e-7`, `+2.8e-6`).
The trimmed vertex is the cause as stated: the cube's corner stands
`20ε` inside the drum's wall, the wall's cell at the floor sags `2.94e-7`
(`du²/8`), and no direction parts the two hulls (the nearest points'
`−5.1e-7`). Recentred and rescaled, the pair parts at `2^-2` (`+1.6e-9`)
and below (`2^-4 +1.9e-8`): the cell's `u` must come under
`√(8δ/R) = 4e-4`, two to four levels past depth 40. So it is reached,
past the floor. The face-level depth gap read at the root
(`parted_in_depth`, `crates/topo/src/clearance.rs:5377`) refuses the
same `20ε`: its two pads are `2 × sweep_pad_width = 24ε`
(`census::depth_gap::gap`, `boxes::sweep_pad_width`). The cell's own
radius reads it at every depth.

**Cause 2, "no presentation reads the cell", holds one witness of two.**
- **Strut.** The cell at the strut vertex `4v1` is unread at every
  depth. Shrunk toward the vertex it holds the seam, the rim circle
  and the section ellipse down to `2^-10`. With nothing held out it
  falls through `beside_curve` and `beside_wall` to `present_chart`'s
  `beside_line` fallback (`Local(None)`); with the vertex held out
  alone it refuses in `present_quadrant` and `leaves_line`. That is
  not what holds the pair: the cell's part is the cell (the exact part
  reads the hull's gaps), and the vertex is within `0.9ε` of the
  plane, so no reading parts it along the plane's normal. The
  nearest-points direction parts the whole cells at the floor by
  `6.66e-4`.
- **Fillet.** This one is the cause. The cell holding the vertex `19v5`
  holds the section ellipse `e1` and the line `e2` there (`u = 2π`).
  With nothing held out it is unread (the same fall-through:
  `corner_of`, `crates/topo/src/injective.rs:10147`, names a corner
  only against a near edge or a lone near vertex). Held out alone,
  the vertex reads `Of(corner = true)`. Read whole, the cell overlaps
  the plane cell along every direction tried (by `3.2e-5` to `2.8e-3`). Its
  face's part is its side and a sliver, and that part parts the floor
  pair along the walk's own directions (`axA +1.69e-4`, `ctr +6.3e-5`).
  Shrunk to `2^-2` toward either end of its side, the cell leaves the
  vertex and reads `Vacuous` or `Outside`. Whole hulls part at the rescale `2^-4`
  (`+3.0e-5`), four or more levels past the floor.

**The smallest fixes, each filed:**
- **A direction** (EMBEDWALK, `support_separation`,
  `crates/topo/src/clearance.rs:5505`): the bound holds along any `n`,
  so choose `n` by the two hulls' supports, for instance a local search
  from the best of the five toward the largest gap, and certify along
  it as now. Parts `review_curved` and the strut at the floor. Filed as
  `the-support-test-reads-five-fixed-directions-and-misses-the-one-that-parts-a-curved-cell-from-its-partner`.
- **The depth about a cylinder cell's axis** (EMBEDWALK): the cell lies
  at its radius exactly, and a partner's plane part lies within its
  farthest corner's radius (distance from a line is convex). Parts the
  trimmed vertex at every depth. Filed as
  `a-cylinder-cell-sags-past-a-gap-of-a-few-band-widths-at-the-depth-floor-where-its-radius-reads-the-gap`.
- **A corner part with nothing held out** (EMBED,
  `injective::present_chart`'s protocol, together with PR 8923's
  posture question): the fillet's corner reads with its lone vertex
  held out, and its part parts the pair at the floor. Filed on EMBED's
  slate as
  `a-curved-faces-corner-cell-has-no-part-reading-with-nothing-held-out`.

None of the four is a contact within the band, so none is re-banded.
Not traced here: cause 3 (`review_6020_seam_poses`), the inflection
ruling, and the `band_mixed_chain_across_a_cut` rows, which this row
names under cause 1.

## Measured: a torus cell whole beside a plane's part (2026-12-11, the umbrella's second residue trace)

From `budget-refusals-on-valid-bodies-at-the-merged-gate`'s
`## Traced (2026-12-11, …)` (`embedwalk/umbrella-trace-2-probe`, MEASUREMENT ONLY: the gate's ask logged and passed on main `7a8a776386`, each refused pair traced, each departure split's presentation states named; hosted `probe.yml` runs 48704418242 and 48707744177, slow set, default ε). `sweep`
`germ_plane_torus_frame::a_band_pose_under_the_tubes_top_reaches_the_donuts_door`
(the plane `y = 0.5 − δ` against the donut, major radius 2, minor 0.5,
for `δ` of `5e-7` to `1e-3`) refuses `Budget(Depth)` on Torus `2v3` /
Plane `4v3` and its mirror Plane `3v1` / Torus `12v3`, and once
`Budget(Pairs)` (run 48704418242's third refusing ask, 183 s). The test
times out at 360 s with asks still to come.

The plane cuts the tube's top in two circles about `2√δ` apart. The
torus face `2v3` starts at the inner circle (`v ≥ 1.57221`), and the
plane face lies beyond. The two share nothing. At the floor (depth 40)
the torus cell `u ∈ [8.70074, 8.70381]`, `v ∈ [1.57221, 1.57834]` is
about `6e-3` m along the tube, wider than the strip between the
circles, and `parted_on_faces` reads it whole against the plane's part
(`parts=whole/part1`). Both cells are `Undecided`. Their carriers'
samples come within `1.7e-5` with the normals 179.8° apart: the
carriers are tangent there across the cap. The best of the five
directions reads `−2.2e-16`, and the samples' nearest-points direction
`−3.5e-3`. The split histogram of the refusing ask: 24,069 splits on
each of the two pairs at the distance arm (lower bound at or below
zero, `shares-nothing`), and 32,287 on each of `8v1` / `11v5` and
`5v1` / `12v1`, the same kind.

The `Budget(Pairs)` ask refuses on Plane `3v1` / Torus `8v3`, which
share one edge and vertex `4v3`, at the departure arm (32,925 splits),
with the carriers 179.9° apart beside their shared circle. That is
`a-grazing-planes-bodies-run-the-distance-walk-to-the-depth-floor`'s
shape, and it is not traced further here.

## The drum's trimmed corner (2026-12-11, PR 8948)

`reach_wall_chord_rows::a_vertex_on_a_curved_face_is_confirmed_by_its_trim`'s
pair, Cylinder `3v1` / Plane `6v1` at `δ = 20ε`, is now parted by the
plane part's greatest distance from the drum's axis (`clearance`'s
`parted_about_loci`). It is pinned `Embedded` at the gate's budgets by
`reach_wall_chord_rows::a_cube_corner_twenty_eps_inside_the_drum_wall_is_embedded_at_the_gate`.
The other five rows above were not re-measured. `review_curved`'s plane
lies outside the wall. PR 8948 at first raised a point set's least
radius to a reading along the direction to its nearest point
(`least_off`). Its review fix pass measured the gate's ask with and
without that raise over `sweep`, `topo`, `mesh` and `editor-core`
(instrument `embedwalk/budget-remeasure-instrument`; runs 48829974801 /
48830026274 and 48829268549 / 48829280377): no test's set of verdicts
moved. So the raise was removed, and `review_curved`'s floor pair is
left to the support search (PR 8945), which parts it.
