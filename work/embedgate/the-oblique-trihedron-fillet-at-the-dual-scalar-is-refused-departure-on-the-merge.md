---
id: the-oblique-trihedron-fillet-at-the-dual-scalar-is-refused-departure-on-the-merge
kind: issue
title: The oblique trihedron's fillet at the dual scalar is refused Departure at rest on main's merge, green on both parents
status: review
opened: 2026-12-21
priority: P1
cost: M
branch: embedgate/oblique-trihedron-departure
refs: [a-torus-or-cone-corner-at-a-vertex-alone-reads-no-quadrant]
pr: 9757
---


## Finding

`sweep::all general_circle_octant_dual::the_oblique_trihedron_fillets_at_the_dual_scalar`
(`crates/sweep/tests/general_circle_octant_dual.rs:98`) is red at every ε
on EMBEDGATE's merge of main into the gate (PR 9689, CI kernel job
156425260579): "the oblique trihedron fillets at a dual: BlendRefusal {
Fillet, NotFinished { EmbeddingUncertified { Uncertified { 7v1, 14v7,
Vertex(20v1), Departure } } } }". It passes on both parents, run locally
at dev: main `1f6c5958fc` in 0.8 s and the gate `c4175e1de3` in 0.2 s;
PR 9561's kernel job had it green. So it is a gate×main interaction. It
is still red on the gate tip `2f3cc3c2a1`.

The `f64` twin of the same fillet,
`sweep::all m5_pr12_fix_pass::f4_an_oblique_trihedron_builds_and_passes_tier_3`
(slow set, `crates/sweep/tests/m5_pr12_fix_pass.rs:231`), is refused the
same way on the merge (locally at dev, 37 s), so the dual's
`operand: None` is not the cause.

Two pairs refuse, one behind the other, each a fillet corner sphere
against a face it touches at a vertex the two share alone:

- A: `7v1 × 14v7` at `20v1`, the one CI names;
- B: `1v5 × 13v5` at `31v1`, which refuses in A's place, with the same
  arm, once A is kept off the certificate (Trace).

## Diagnosis

**The faces.**

- A: `7v1` is the cube's bottom plane, `z = 0` (normal `−z`). `14v7` is
  a fillet corner sphere, centre `(0.7674153, 0.08, 0.08)`, radius `0.08`,
  its frame's axis `+y` and `u_ref` `−z`. `20v1` is the sphere's lowest
  point, `(0.7674153, 0.08, 0)`, where it touches the plane
  tangentially. In the body (read on the pre-merge gate, where the fillet
  finishes) `20v1` is a vertex of four faces: `14v7`, `7v1` and the two
  fillet cylinders `22v1` and `27v1`.
- B: `1v5` is another corner sphere, centre `(0.92, 0.08, 0.1256167)`,
  radius `0.08`, axis `−y`, `u_ref` `+x`. `13v5` is a face of the tilted
  cube (normal `(−0.2754, −0.2754, 0.9211)`). They share `31v1` alone.

**The sphere side is never presented.** At every cell of the sphere
holding the vertex, at every depth, `injective::present` answers
`Unpresented::Structural(Stuck::Vertices([v]))`, from `unread_corners`
(by way of `beside_curve` or `present_posed`). Of 531 `first_order`
calls on pair A, the sphere side was presented in none; the plane side
was presented in some. With no pieces of the sphere, the departure reads
no separator, and the walk splits to the depth floor (pair depth 76 on A),
where the floor reads as `Uncertified { Departure }` at the vertex.

**The corner no chart reads.** At the vertex the sphere's boundary is two
walls:

- A: edge `47v3`, the chart's seam meridian (a use held on `u = 0`, from
  the pole `17v5` at `v = −π/2` down to `20v1` at `(0, 0)`), and edge
  `37v3`, a general circle (its plane's normal starts `(−0.7071, …)`; no
  coordinate line of the chart), from `20v1` to `30v1` at
  `(2.8511, −0.2790)`.
- B: edge `36v3`, the meridian `u = 1.8613`, and edge `45v3`, a general
  circle.

`unread_corners` finds, on the sphere's own chart and on its one pose (the
general circle's): `lines`, `corner_read`, `beside_read` and `far_read`
all false. No chart of the sphere makes both walls coordinate lines: each
wall is a great circle, and the two planes are not orthogonal on the
oblique clip, so no chart holds one as its equator and the other as a
meridian; the chart whose pole is `v` holds both as meridians, which meet
at its pole alone, and `at_its_pole` excludes it. The corner is a
coordinate line meeting a curved wall at a vertex shared alone, which
none of `reading_in` (on `corner_of`), `vertex_corner_in` or
`curves_corner_in` reads.

On A the floor cells lie across the seam, `u ∈ [2π − δ, 2π]`,
`v ∈ [0, δ]`, opposite the face's quadrant at the vertex (`u ≥ 0`,
`v ≤ 0`): they hold the vertex but none of the face's interior.

**A plane through the vertex would part them at first order.** The two
faces are tangent at `v` (the sphere leaves the plane at second order
along its normal), but in their common tangent plane at `v` their sectors
are apart: between the plane's sector and the sphere's lie the two
fillet cylinders' sectors, each a right angle. So a plane through `v`
whose normal lies in the tangent plane, between the sectors, leaves each
face at first order across it. The order-two contact is along the normal,
which that separator does not read. What is missing is the sphere's
corner presented as pieces, not a reading of order two.

**Where an option would land.** Option 1 below lands in the presentation
(`unread_corners` and the corner readings), not in `sign_on`; the pieces
it presents would then be read by `sign_on`'s existing corner arms
(`Zero::Point`, `Zero::Corner`) unchanged. Option 2 lands in
`clearance`'s routing. Option 3 would be a new arm in `first_order`. None
touches `sign_on`'s per-axis reading, which the pinned-joint fork (PR
9753) concerns.

## Trace

Instrumentation (2026-12-22, dev, the dual row): `eprintln` at
`clearance`'s depth-floor refusal, in `injective::first_order` before its
departure fallback, in `pieces_parted`, and in `unread_corners`. The
patches are `probes/oblique-trihedron/merged-gate-probe.patch` (on
`2f3cc3c2a1`) and `probes/oblique-trihedron/pre-merge-gate-probe.patch`
(on `c4175e1de3`).

- **On the gate tip** (`2f3cc3c2a1`): pair A reaches `first_order` 531
  times. Its floor pair is routed (`routed = true`, `alone = true`):
  `clearance`'s routing of a pair whose faces share no edge, which main's
  `d244898697` ("route a pair of faces that share a vertex alone to the
  certificate beside it", PR 9557) brought in.
- **The routing swap.** With the pre-merge gate's condition put back on
  the tip (`&& sh.shares_edge()` on the routed arm), A no longer refuses
  and B refuses instead: `Uncertified { 1v5, 13v5, Vertex(31v1),
  Departure }` at pair depth 78. B is not routed. Its near set is
  `Near { edges: [], vertices: [31v1] }`, read off `Near::of` with the
  lone vertex in the shared cells. That is why the routing looked ruled
  out: putting the condition back moves the refusal to B without
  changing its arm.
- **On the pre-merge gate** (`c4175e1de3`): the same body, with the same
  four faces at `20v1`, finishes. `first_order` is never asked about
  `7v1 × 14v7`, nor about any pair with a sphere whose faces share no
  edge (0 calls). Its routing kept a pair that shares a vertex alone off
  the certificate.
- **On main**, the fillet's finish asks no embedding question.

## Options considered

1. **A corner reading for a coordinate line meeting a curved wall at a
   vertex shared alone**, on a sphere or on any chart: the corner
   presented as pieces, so `first_order`'s planes through the vertex read
   it. A new reading.
2. **Keep a pair whose faces share a vertex alone off the certificate**
   where a face's presentation is `Structural` at that vertex, as the
   pre-merge gate kept every such pair: a change to what PR 9557 routes,
   and to what a refusal there means.
3. **Read such a pair off tier 3's facts at the vertex**: the faces'
   sectors at `v` are apart in their common tangent plane, by the faces
   held between them. A new arm.

## Fix

Ruled local (2026-12-22): this is no missing reading.
`vertex_corner_in` / `present_vertex_corner` already read a corner of one
line and one curve at a vertex shared alone. What refused the sphere's was
`quadrant_chart`, a surface-kind match admitting a plane and a cylinder
(`work/embedchart/a-torus-or-cone-corner-at-a-vertex-alone-reads-no-quadrant.md`,
which says the reading "is sound on any chart regular over R"). PR 9557's
routing stands.

- `line_quadrant_chart` admits a sphere for the line-and-curve corner
  only. `curves_corner` keeps `quadrant_chart`, a plane and a cylinder.
- `quadrant` asks `chart_regular` of its reach. A sphere's quadrant is
  read only where its latitudes are decided strictly inside each pole
  latitude's enclosure. A reach up to a pole is left to a smaller cell.
- On a sphere a corner is admitted only where `present_vertex_corner`'s
  side test decides it convex (`vertex_side`, `sphere_admits`), in
  `vertex_corner_in` itself, and only at a vertex decided off the
  chart's poles. A reflex corner, or one whose side is undecided, is read
  by no quadrant on that chart; where no chart reads it (the stored one
  and every pose), `unread_corners` types it `Structural`. The side is a
  point read, so a cusp's side is a rounding's
  (`work/embedchart/a-quadrants-side-test-decides-a-cusps-side-at-a-rounding.md`).
  A sphere's poses
  carry no pose's own `Structural` (`present_posed`), so without this
  filter a reflex corner's stored `Structural` was lost to a pose's
  `Local`.

What it reads:
- Pair A's sphere side is presented at 20v1 as `Zero::Point` in the cells
  about it. The dual row and its `f64` twin finish.
- Where the dual row's time goes (dev, 17.8 s, a timing probe on
  `clearance`'s near-pair arm): the gate's whole-body ask asks 1,821
  plain near pairs in 11.7 s. The asks are spread over the body, the top
  five face pairs 1.2–1.8 s each, four of them against the fillet's faces
  `27v1`, `29v1` and `30v1`. Its 16 routed vertex-alone asks take 0.11 s
  and no pair is routed to a shared edge. So the cost is the finish's own
  certification, not the routing. Why the pre-merge gate took 0.2 s was
  not traced.
- With A's routing put back to the pre-merge gate's
  (`&& sh.shares_edge()`), pair B certifies too. Both rows pass in both
  modes (dev: 23.4 s and 40.8 s plain, 19.6 s and 36.7 s swapped).
- A cell that holds the vertex and none of the face, across the seam, is
  presented as its quadrant at the vertex. That is a superset of the
  face's part of the cell, which is empty: read loosely, as the
  cylinder's periodic axis is, never as a piece off the vertex.
