---
id: curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented
kind: issue
title: "The curved witnesses' last budget refusals: a thin curved sliver's departure along its long shared edge spends the pair budget, and a pair beside a shared vertex reaches the depth floor on the distance path"
status: closed
closed: 2026-12-16
opened: 2026-12-10
priority: P1
refs: [the-support-test-reads-five-fixed-directions-and-misses-the-one-that-parts-a-curved-cell-from-its-partner, a-cylinder-cell-sags-past-a-gap-of-a-few-band-widths-at-the-depth-floor-where-its-radius-reads-the-gap, a-curved-faces-corner-cell-has-no-part-reading-with-nothing-held-out, a-slabs-two-caps-k-eps-apart-sharing-nothing-spend-the-pair-budget-in-the-distance-walk, valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main, a-curved-pair-parting-within-two-bands-of-a-shared-edge-is-not-read-on-the-strip, a-thin-curved-sliver-holding-both-shared-edges-is-halved-along-its-length-until-its-cells-are-as-short-as-it-is-wide]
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

## Re-measured on main (2026-12-16, lane `curved-remeasure`, MEASUREMENT ONLY)

Every witness above, re-run on main `3ca3f2c139` at the gate's budgets
(depth 40, 65,536 pairs) with the gate's ask logged and passed
(`embedwalk/budget-remeasure-instrument`'s hook, cherry-picked;
`Crossing` read through its accessor). The default ε is `1e-9`, so its
row and the `1e-9` row are one reading, run twice. Hosted `probe.yml`,
`sweep`, slow set, per-test cap 900 s:
49874311384 (default), 49874379425 (1e-6), 49874426253 (1e-9),
49874476301 (1e-12). The refusals were then traced with each ask's
splits tallied by face pair and arm (`near:<arm>:<shared>` for the
certificate's split, `dist` for the distance path), the deepest cells'
sizes, and each body's pose label, cap 1800 s: 49893689503 (default),
49893740649 (1e-6), 49893784802 (1e-12). Counts are asks (one per
solid each test builds); `E` is `Embedded`.

| witness (`sweep`) | default = 1e-9 | 1e-6 | 1e-12 |
|---|---|---|---|
| `review_arm_vs_reach_probes::review_curved` | 936: 920 E, 8 `Budget(Pairs)`, 8 `Departure` at an edge | 85 of the run before the cap: 80 E, 5 `Budget(Pairs)` | 1,080: 1,060 E, 20 `Budget(Pairs)` |
| `reach_wall_chord_rows::a_vertex_on_a_curved_face_is_confirmed_by_its_trim` | 9 E | 9 E | 9 E |
| its pin `a_cube_corner_twenty_eps_inside_the_drum_wall_is_embedded_at_the_gate` | 4 E, passes | 4 E, passes | 4 E, passes |
| `a_box_along_a_fillets_line_arc_junction::a_box_along_an_inflection_ruling` | 454: 394 E, 40 `Departure` at a vertex, 20 `Crosses`, no `Budget` | 255 before the cap: no `Budget` | 454: 394 E, 44 `Departure`, 12 `Crosses`, 4 `Budget(Depth)` |
| `a_split_through_a_wrap_edges_vertex::a_boolean_through_a_strut_vertex_…` | 435: 347 E, 88 `Departure`, no `Budget` | the same | 435: 347 E, the rest `Departure`, no `Budget` |
| `band_turn_overrun_fillet::the_sweep_builds_every_convex_overrun_…` | 1,134 E | 1,134 E | 1,134 E |
| `band_mixed_chain_across_a_cut::a_{chamfer,fillet}_band_crosses_a_posts_cut_as_one_face_at_interval` | 61 each: 12 E, 49 `Departure` at an edge, no `Budget` | 56 before the cap: 12 E, 44 `Departure` | 31 each: 12 E, 19 `Departure` |
| `review_6020_seam_probes::review_6020_seam_poses` | 944: 940 E, 4 `Budget(Depth)` | 856 E | 720: 708 E, 12 `Departure` at a vertex |
| `germ_plane_torus_frame::a_band_pose_under_the_tubes_top_reaches_the_donuts_door` | times out in its first pose (`δ = 5e-7`): 6 E, 9 `Budget(Pairs)` of 15 | fails at `δ = 1e-6` before any refusal (GREEN's `main-red-the-band-pose-at-the-tubes-top-escalates-the-tangent-touch-moot-at-1e-6`) | times out in `δ = 5e-7`: 6 E, 13 `Budget(Pairs)` of 19 |

**What no longer refuses.**
- **`review_curved`'s floor pair** (Cylinder `6v1` / Plane `9v1` and its
  mirror) refuses nowhere: PR 8945's searched direction, as its row
  says. Its unions now read `Embedded` at every ε but 1e-6, where they
  do not build. That is GREEN's
  `main-red-review-curveds-union-now-embeds-where-its-departure-pin-refuses`.
- **The trimmed vertex** embeds at every ε (PR 8948).
- **The fillet overrun** embeds at every ε, since PR 8930
  (`embedcone/cell-floor`). Bisected at the default ε: its merge's
  parent still refuses 2 asks at Cylinder `5v3` / Plane `8v1` (run
  49906318061), and the merge embeds all 1,134 (49906614907). EMBED's
  `a-curved-faces-corner-cell-has-no-part-reading-with-nothing-held-out`
  is closed here with the full bisect.
- **The strut and the two chain rows** refuse no `Budget` at any ε.
  What they refuse is `Departure`, at the cylinder's section edge on the
  strut (EMBED's
  `a-curved-cell-parted-at-the-depth-floor-leaves-its-union-refusing-departure-at-the-shared-section-edge`)
  and at a shared edge, Cylinder/Plane, on the chain rows. Neither is
  this row's class.
- **The inflection ruling** refuses no `Budget` at the default ε. Its
  20 `Crosses` at the cylinder `6v1` (`d` 5.7e-11; 2.2e-13 at 1e-12;
  9.4e-7 at 1e-6) are EMBEDCORNER's
  `valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main`.

**What still refuses a budget: two classes, neither a curved cell read
whole or unpresented.**

1. **A thin curved sliver's departure along its long shared edge
   spends the pair budget.** The `Budget(Pairs)` refusals of
   `review_curved` and the torus cap, all on the certificate's arm
   (`near:Departure:edge`), none at the depth floor:
   - `review_curved`, pose `r=0.05 c=-0.05 θ=0.001` (both `lb`; at 1e-12
     also `θ=1e-4` and `r=0.5 c=-0.5 θ=1e-4`). A four-face piece: a
     cylinder strip 1e-3 rad wide (`5e-5` m) and a plane strip `1e-4`
     wide, both `0.3` long, closed by two end faces `1e-4 × 1e-7`
     (`1e-8` at 1e-12). Cylinder `2v1` / Plane `3v3` and `10v5` / `11v1`,
     which share the long edge: 65,525 of the ask's 65,527 splits are
     that pair's, at pair depth 26, with cells `7.3e-5` m along the edge
     (`a.du = 1e-3` rad, `b.du = 5e-5`). So about 4,000 cells along
     `0.3` m are still split, at 73,000 bands. These pairs are not in the
     2026-12-10 table, so whether they refused then is not known.
   - The torus cap, `δ = 5e-7`: the three-face piece of the tube above
     the plane, Torus `3v1` / Plane `8v3` and `7v3` / `10v1`, which share
     the section circle. 33,528 and 31,935 splits on the two
     plane-against-torus pairs at pair depth 31–32, with cells about
     `3e-3` m (`1.5e-3` rad by `1.4e-3`). The faces leave the circle
     about `√(2δ/r) ≈ 1.4e-3` rad apart (not read off the cells).
   - At 1e-6, `review_curved` pose `r=0.5 c=0.5 θ=-1e-4` (and `-1e-3`):
     Cylinder `6v1` / Plane `7v3` and Plane `3v1` / Cylinder `6v3`, the
     same arm, 65,115 splits at pair depth 69, with cells about `3e-6`
     m. That is three bands, so this pose is the band's question at
     1e-6.

   The nearest open rows are EMBED's
   `a-curved-pair-parting-within-two-bands-of-a-shared-edge-is-not-read-on-the-strip`
   (the strip grows only plane faces to line edges) and EMBEDCORNER's
   strip readings, which are plane-only. Neither names this budget, so
   it stays here.

2. **A pair beside a shared vertex reaches the depth floor on the
   distance path.**
   - `review_6020_seam_poses`, pose `cbore in t0.2 a0.001 s1` and
     `s-1`, Plane `4v1` / Cylinder `9v1` and its mirror Cylinder `1v13` /
     Plane `4v1`: the floor refusal is on the distance path
     (`dist:below`, 217 splits) at pair depth 79. The cells there are
     `1.0e-6` and `1.1e-6` m, a thousand bands. The same pair spends 96
     splits at the certificate's arm at their shared vertex
     (`near:Departure:vertex`, depth 43).
   - `a_box_along_an_inflection_ruling` at 1e-12, Cylinder `6v1` /
     Plane `14v5` and `6v1` / `10v5`: 158 splits at the shared vertex,
     64 on the distance path, to pair depth 80, with cells `5e-7` to
     `1e-6` m. Then `Budget(Depth)`.

   Not traced: which distance the walk cannot bound at that size. The
   pair shares a vertex, and a cell beside it but not holding it is
   asked its lower bound, which tends to zero toward the vertex. Nor
   whether the routed near set should have held these cells.

**Routed elsewhere: the torus's distance pairs.** Its 9-face asks
(`Budget(Pairs)` named Torus `2v3` / Plane `4v3`, Plane `3v1` / Torus
`12v3`, Plane `8v1` / Torus `10v3`) spend the budget on the distance
path: Plane `8v1` / Torus `11v5` takes 35,711 splits and `3v1` / `12v3`
takes 28,879 (`dist:below`), each a pair that shares nothing. The walk
runs out of pairs at about pair depth 40, with cells `4e-3` to `6e-3` m.
Two faces that share nothing walked to the pair budget are the shape of
`a-slabs-two-caps-k-eps-apart-sharing-nothing-spend-the-pair-budget-in-the-distance-walk`.
That row's decided fix, one least-distance bracket per share-nothing
pair refined against the band, would part these at their gap if the gap
clears the band. Their gap is not measured here.

**Not verified.**
- Whether the 1e-6 rows of `review_curved`, the inflection ruling and
  the chain rows refuse past the 1800 s cap.
- Every torus pose past `δ = 5e-7`. The test does not finish within
  1800 s with the gate logged.
- What pair class the `Departure` refusals are. That is not this row's
  question.

**Owed.** Two traces, one per class above: the departure arm's
reading along the sliver's long edge (why a cell `7e-5` long does not
part a `1e-3`-rad wedge), and the distance path's lower bound beside a
shared vertex at the floor. The tally that read both is in this
lane's PR body: a split hook in `clearance::walk` and an arm tag at the
two split sites, over the gate-log hook.

## Traced, and closed (2026-12-16, lane `curved-traces`, MEASUREMENT ONLY)

Each class was traced on main `3bd6ef169f` with the instrument PR 9474
used: the gate-log hook and the split tally. A note of what
`injective::first_order` read was added (presentations, near cells,
each carrier arm's sign and sine, the exit), along with the axis
`split_by` halved. For distance-path splits it adds the cells' box
separation, their distance to each shared vertex and the angle between
their normals. Each witness ran alone on hosted `probe.yml`, `sweep`,
slow set:
- 49920484658: `review_curved`'s sliver pose and the 6020 counterbore
  pose, default ε;
- 49920515548: the inflection ruling, `1e-12`;
- 49920616524: the torus cap at `δ = 5e-7`, default ε.

The probe branches are deleted. The verdicts match PR 9474's.

**Class 1 is filed as its own row:**
`a-thin-curved-sliver-holding-both-shared-edges-is-halved-along-its-length-until-its-cells-are-as-short-as-it-is-wide`
(EMBEDWALK, P2, `design: true`).
- On `review_curved`'s lens, neither face is presented while both
  cells' balls hold both shared edges. The wall names `u` and the plane
  names nothing, so `Refine::of` carries no axis. The metric rule then
  halves the 0.3 m length about 41,000 times, until cells are
  `7.3e-5` long, as short as the lens is wide.
- Once a pair holds one edge, the carrier arm's sine reads `[≈0, θ]`,
  because the first cut across lands on the lens's middle, where the
  faces run parallel. The budget runs out at pair depth 26.
- The torus cap is the second phase alone. Its strip's sine reaches
  zero at the tube's top, and the walk halves along the 12.6 m circle.

Three candidate readings are in that row, none chosen:
1. a lens reading by curvature across two opposite zero sides;
2. a `Local` read off something tighter than the cell's circumscribed
   ball;
3. axis rules only, the `(Some, Some)` case and EMBEDCONE's straddling
   sine.

**Class 2 points at EMBEDCORNER's
`valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main`**,
with this trace added there as dated evidence. Both witnesses are a
pair sharing a vertex alone whose faces leave it tangent:
- **The 6020 counterbore.** The floor beyond the cut's tangent line
  against the bore wall below the cut, gap about `1.7·s²` from `P`,
  in band out to `7.7e-5`. The floor's cells are `6.9e-5` from `P`.
- **The inflection ruling at `1e-12`.** `6v1` against `14v5` and
  `10v5` at `25v1`. The same pairs read `Crosses` at `d ≈ 2.2e-13` in
  other asks.

In both, the cells' balls clear the vertex at the band, so `Near::of`
is empty and the pair goes to distance, where the boxes' separation
reads under Kε to the floor. That row's mechanism names this route,
and its fix is EMBED's three-distances unit (PR 8408), on which it is
parked. EMBEDWALK's
`two-plane-faces-converging-on-the-lying-pyramids-corner-reach-the-depth-floor`
is the plane–plane instance of the same shape.

Nothing is left in this row, so it closes.
