---
id: a-concave-crease-between-a-cylinder-and-a-plane-beside-a-seams-vertex-refuses-departure
kind: issue
title: A plane face's cell beside a horn's vertex (a line tangent to an arc there, doubling back), holding both walls with the vertex out of reach, is read through the vertex by line_onward and is Local, so the pair against the cylinder splits Departure to the depth floor
status: closed
branch: embedcorner/horn-beside-vertex
opened: 2026-12-10
priority: P0
cost: M
refs: [no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth, the-departure-arm-refuses-valid-bodies-at-the-merged-gate, a-lens-closed-at-one-named-vertex-is-read-by-no-corner]
pr: 9516
closed: 2026-12-19
---

## Finding

Measured by EMBEDSMOOTH's lane `embedsmooth/tangent-seam` (2026-12-10),
release, with a temporary probe calling `topo::clearance::embedded` on
the bodies of `crates/editor-core/tests/intent_s6_d_tangency.rs` and
`intent_s6_e_traced_on_a_face.rs` (30 readings). Once a pair across a
`Seam` is read at second order (`seam_parted` in
`crates/topo/src/injective.rs`), no reading refuses across a seam, but
none goes Embedded either. Each now refuses `Uncertified { Departure }`
across a different edge:

- **Cylinder/Plane across a `Crease(Concave)`** near the seam's vertex,
  the bulk: `7v3 × 8v3` across `14v3` near vertex `11v1` (the departure
  refining the second face to the depth floor); `3v1 × 11v1` across
  `12v3`; `4v1 × 11v1` across `11v3`; `3v1 × 10v1` and `4v1 × 10v1`
  across `10v3`; `3v1 × 8v7` across `22v1`.
- Plane/Plane at vertex `8v1`.
- Plane/Cylinder across a `Crease(Convex)` at `21v1`.

Not traced further. The cylinder's cell beside the seam's vertex is the
reflex-corner cell of
`a-cell-beside-a-reflex-chart-corner-on-its-unshared-clip-names-no-zero`,
so where the cell is presented, and whether the carrier arm
(`creased`) offers a sign on its corner piece, is the first thing to
read. These are gate-only refusals: the tests pass on main.

## Measured on the gate's landing census (2026-12-15)

The EMBEDGATE landing census of the at-rest gate covered the `sweep::all`
tests that PR 9341's closure run (run 49464544852) never reached. Each
test below is green on main `adb627477f` and red on `embedgate/gate`
`9c2e89f274`, run in CI's closure config (`--profile ci`, opt-level 1).
So each one is a **gate-landing blocker**. The pair was read off the
refusal. Kinds and edges come from a probe that was measurement only,
at the gate's refusal, on the first refusing body. This row's priority
is left as it is.

- `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_at_its_seam_splits_alike_under_either_normal`
  (`crates/sweep/tests/common/bores.rs:108`, tilt 0.2, azimuth 0, s = 1)
  is refused `Uncertified { 1v9, 2v5, Edge(6v1), Departure }` at the
  split's finish (`ResultNotAtRest`). That is Cylinder `1v9` against
  Plane `2v5` across the bore's rim circle `6v1`, where the splitting
  plane touches the rim at its seam. EMBEDCORNER's closed
  `a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner`
  and `a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth`
  name this test. Placed here by shape: a cylinder against a plane,
  across a circle, beside a seam. Whether the rim is read as a concave
  crease was not traced.
- **The closest owner, unconfirmed:**
  `verbs_germarms::a_bar_tangent_to_the_wall_answers_at_its_closed_forms`
  (`crates/sweep/tests/verbs_germarms.rs:622`, pipe ∪ bar). It is
  refused `Uncertified { 4v1, 10v3, Edge(13v3), Departure }`, Cylinder
  `4v1` against Plane `10v3` across circle `13v3`, and on a second body
  `Uncertified { 1v1, 10v7, Edge(32v1), Departure }`, Plane against
  Cylinder across circle `32v1`. Whether a seam's vertex is beside these
  edges was not read.

## Traced by `embedchart/concave-crease` (2026-12-15)

Measured on main `ae76a86e0f` merged with `embedgate/gate` `02521bcdfc`,
`--profile ci` at opt-level 1, with a trace that is measurement only
(`origin/embedchart/concave-crease-measure` `149da776e4`, `CC_TRACE=<face>`:
each departure call on that face, its presentations, the site of every
`Local(None)` and each face's point-key naming). On main neither witness
test reaches `departure` at all (zero calls with every face traced), so
"green on main" is "never asked there". Neither witness is the
reflex-corner cell of
`a-cell-beside-a-reflex-chart-corner-on-its-unshared-clip-names-no-zero`
(closed, PR 8667). The row moved here from EMBEDCHART on that trace and was
retitled to the second witness's finding. The first witness is its own
row, `a-lens-closed-at-one-named-vertex-is-read-by-no-corner`.

**`verbs_germarms::a_bar_tangent_to_the_wall_answers_at_its_closed_forms`,
pipe ∪ bar**: Cylinder `4v1` against Plane `10v3` across the circle
`13v3`, classed `Crease(Concave)`. It refuses at the depth floor: about
40 splits, with cells near `6e-6 × 2e-6` in chart. No point-key naming is
involved (both faces' named maps are empty).

- **The shape.** On the plane `10v3` (the bar's face outside the pipe,
  edges `9v3`, `12v5`, `13v3`, `28v1`, `30v1`), the bar's long edge
  `12v5` (a line) ends at `14v1`, where the arc `13v3` leaves it tangent
  and doubles back: a horn. Tier 3 keeps two ties at `14v1` on the plane.
  On the cylinder `4v1`, `14v1` joins the top rim's arcs `18v5` and `13v3`
  at chart `u = 3π/2`.
- **The plane is unpresented.** Its cells beside the horn hold the line
  and the arc, with the vertex about `6e-6` off and not shared in reach
  (`near.vertices` is empty). Each is `Local(None)`:
  `present_curved_as` → `graph` → `graph_read` → `line_onward`, which is
  `Structural` at `14v1` because a horn's line does not advance onward,
  and the whole presentation then reads `Local`. Example cell: plane
  `u (−1, −0.9999980926513672)`, `v (−8.58e-6, −5.72e-6)`.
- **The cylinder's partner cell** has its `XHi` exactly at `3π/2`, the
  vertex's column (`u (4.712382988272237, 4.71238898038469)`,
  `v (1.6999967575073245, 1.7)`). It presents `Past(YHi, 13v3)`: its top
  side runs on past the shared cell onto `18v5`. The plane's carrier does
  not sign a `Past` without a partner, and the cylinder's carrier has no
  plane presentation to sign, so every child splits.
- One cylinder column left of the vertex, the cylinder presents
  `Side(YHi, 13v3)`, the plane's carrier signs it (rate 1, parted) and the
  pair certifies. What refuses is only the vertex's column against the
  horn's cells.

The closed rows near this one: `a-plane-horn-at-one-tied-end-is-read-from-its-line`
reads a horn at its tied end in reach, and
`a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes`
reads converging walls with no vertex in reach. Here the cell is beside
the horn's vertex and is read through it. The parked
`a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path`
may be the same exit: not compared.

**Untraced**: this test's second body (`Uncertified { 1v1, 10v7,
Edge(32v1), Departure }`, Plane against Cylinder across a circle; the trace
shows a plane `Local(None)` against a cylinder `Side` across a convex
circle on one body of the run, unconfirmed as that one), and the 30
editor-core readings of the Finding above.

## The traced boss on the bottom cap, a witness (2026-12-20, EMBEDGATE)

Two editor-core readings of the Finding are named on `embedgate/gate`
`65d2688e73`, both one body:

- **The cheapest**:
  `editor-core::all intent_s6_e_traced_on_a_face::a_boss_on_the_bottom_cap_stands_outward_and_its_pocket_runs_up_the_wall`
  (`crates/editor-core/tests/intent_s6_e_traced_on_a_face.rs:200`), red
  in 13 s at the union its `tangency` helper builds
  (`crates/editor-core/tests/intent_s6_d_tangency.rs:130`).
- The Python facade's
  `crates/pncad-py/tests/test_traced_profile.py`
  `TracedProfileTest.test_a_boss_traced_off_the_wall_on_the_bottom_caps_chart_stands_outward`
  (subtest `depth=0.5`), its union of the cylinder and the boss.

The union's finding, read by a probe that was measurement only:
`EmbeddingUncertified { Uncertified { a: 4v1, b: 11v1, shared:
Edge(11v3), arm: Departure }, width: Cell }`, the Finding's
`4v1 × 11v1` across `11v3`. The body is valid and main builds it: the
boss hangs below the base, and its long side, the line at `y = −r`,
leaves the rim circle `11v3` tangent, a horn on the plane `11v1`
against the wall `4v1`, the shape of the pipe ∪ bar witness above.
Whether its cell exits at `line_onward` is untraced.
EMBEDGATE's `a-boss-traced-off-a-wall-onto-the-bottom-cap-refuses-departure-at-rest`
is parked on this row.
