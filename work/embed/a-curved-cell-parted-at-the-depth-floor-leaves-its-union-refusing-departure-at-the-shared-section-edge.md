---
id: a-curved-cell-parted-at-the-depth-floor-leaves-its-union-refusing-departure-at-the-shared-section-edge
kind: issue
title: Once the depth floor parts review_curved's and the strut's cylinder cells along a searched direction, their unions refuse Uncertified(Departure) at the cylinder's shared section edge
status: dispatched
opened: 2026-12-10
priority: P1
cost: M
refs: [the-support-test-reads-five-fixed-directions-and-misses-the-one-that-parts-a-curved-cell-from-its-partner, curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented]
branch: embed/section-edge-point
---


## Finding

`embedwalk/support-search` searches a better support direction for a
pair the walk would otherwise refuse at the depth floor
(`clearance::searched_separation`, `crates/topo/src/clearance.rs`). On
the two witnesses of
`the-support-test-reads-five-fixed-directions-and-misses-the-one-that-parts-a-curved-cell-from-its-partner`
that parts the floor pair, and the gate's ask (`clearance::embedded`
at depth 40 and 65,536 pairs) then runs on to the departure arm and
refuses there. These were the same face pairs that refused
`Budget(Depth)`:

| test (`sweep`) | body | verdict |
|---|---|---|
| `review_arm_vs_reach_probes::review_curved`, `r=0.05 c=-0.05 θ=0.001`, `lb` 0.04 and 0.4 | A ∪ B | `Uncertified { a: 6v1 (Cylinder), b: 9v1 (Plane), shared: Edge(10v1), arm: Departure }` |
| the same | B ∪ A | `Uncertified { a: 2v3 (Cylinder), b: 7v1 (Plane), shared: Edge(20v1), arm: Departure }` |
| `a_split_through_a_wrap_edges_vertex::a_boolean_through_a_strut_vertex_keeps_one_face_where_the_piece_goes_round`, phase 2, tilt −0.4 / −π/4 / −0.9, plane `±0.6ε` or `±0.9ε` off the vertex | A ∪ B | `Uncertified { a: 2v1 (Cylinder), b: 5v3 (Plane), shared: Edge(7v1), arm: Departure }` |

Measured with a scratch probe that asks the gate over each solid each
test builds (hosted runs 48705895182 with the search at every depth
and 48710470742 with it at the floor only, against main's 48704137002;
`embedwalk/support-search-probe-head`, MEASUREMENT ONLY). The shared
edge in each is the cylinder's section by the partner's plane, the
boss's bottom (`z = −0.3`) on `review_curved` and the brick's top on
the strut. Each solid is one ask, and each refusal is the body's only
one. The pins are
`review_arm_vs_reach_probes::review_curved_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor`
and
`a_split_through_a_wrap_edges_vertex::the_strut_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor`,
which assert this refusal and say to re-pin when it moves. Both read
it at the default ε and at 1e-12, and the strut's at 1e-6 too (probe
runs 48726486921, 48726495075, 48726491146); at 1e-6
`review_curved`'s pose is in band and its unions refuse to build
(`LineWedges` `Overlap`), so that pin asks nothing there.

Not traced: which cell pair at the section edge the departure arm
refuses, and whether its presentation of the edge or the edge's end at
the vertex is what is missing (`departure-reads-no-curved-corner` in
CLEAR's history is the nearest kin). The other `Departure` refusals
those two tests' other poses and ops read on main are not this row's.

## Re-measured on main (2026-12-16, EMBEDWALK lane `curved-remeasure`)

EMBED is out of usage; EMBEDWALK measured this for it. The two pins
on main `3ca3f2c139`, with the gate's ask logged and passed (hosted
probe runs 49874311384 default, 49874379425 1e-6, 49874426253 1e-9,
49874476301 1e-12):

- **`review_curved_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor`**:
  all 5 asks are `Embedded` at the default ε, at 1e-9 and at 1e-12, so
  the pin fails as GREEN's
  `main-red-review-curveds-union-now-embeds-where-its-departure-pin-refuses`
  says. At 1e-6 it asks nothing and passes.
- **`the_strut_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor`**:
  18 `Embedded` and 6 `Departure` at an edge, Cylinder `2v1` / Plane
  `5v3`, at all four ε. The pin passes at each, 1e-6 included. GREEN's
  2026-12-15 reading of `Budget(Depth)` there does not recur.

So `review_curved`'s half of this row no longer refuses. The strut's
half still does.


## Re-measured (2026-12-20, EMBED measurement lane)

On `origin/main` `faae27bf1b` (near-run in), gate profile (dev,
opt-level 1), the two pins with their assertion bypassed so every
verdict prints (`each_solid_refuses_departure`, scratch switch, not
committed), and a scratch split trace (each certificate split's faces,
depth, arm and cells, logged at the walk's split in `clearance.rs`).

**(1) The witness.**
- **The strut**,
  `a_split_through_a_wrap_edges_vertex::the_strut_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor`:
  passes at 1e-9 and 1e-12. All 6 asks refuse
  `Uncertified { a: 2v1 (Cylinder), b: 5v3 (Plane), shared: Edge(7v1), arm: Departure }`.
  This is unchanged since 2026-12-16.
- **`review_curved`**,
  `review_arm_vs_reach_probes::review_curved_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor`:
  red at 1e-9 and 1e-12, as GREEN's
  `main-red-review-curveds-union-now-embeds-where-its-departure-pin-refuses`
  says. Since 2026-12-16 it has moved back: at both boss lengths `A ∪ B`
  refuses `Uncertified { a: 1v1 (Plane), b: 6v1 (Cylinder), shared: Edge(1v1), arm: Departure }`
  (the same plane-against-wall-cylinder pair at their section edge,
  renamed), and only `B ∪ A` is `Embedded`. At 1e-6 the row asks nothing.

**(2) What moved.** For the strut, nothing that changes the verdict.
For `review_curved`, `A ∪ B` went from `Embedded` (main `3ca3f2c139`)
back to `Departure` by `faae27bf1b`. Not bisected.

**(3) Cause (the strut, first pose: tilt −0.4, +0.9ε).** The pair
`2v1`,`5v3` takes 1,494 of the ask's splits, every one a certificate
split on the departure arm at edge 7v1 (`routed=false` mostly, a few
routed, some with a refine). The deepest pairs (pair depth 75 to 80)
all hold the cylinder cell `u ∈ [0, 1.2e-5]`, `v ∈ [−1e-15, 1.5e-5]`,
which is the corner of `2v1`'s chart where its seam (`u = 0`) meets the
section edge (`v = 0`). That is the strut vertex the brick's top passes
`0.6ε` to `0.9ε` off. So the arm refuses at the section edge's end at the
seam vertex, where the partner plane passes within ε of the vertex. It
does not refuse along the edge. The trace stops at the arm's split
(`injective.rs` `departure` → `first_order`). Which of `first_order`'s
presentations of that corner stays `Local` or straddles was not logged.

**(4) Class (c), a unit of its own**, dispatchable now as a trace and then
a reading: the cylinder's corner at a seam vertex, presented against a
plane that passes within the band of that vertex, read at the vertex
(order zero conceded within ε, as `[topology.tiers]` "A side" states).
None of the in-flight units names this corner: no-run-gate removes a
lever gate, contact-depth reads order two, and the rest of an edge is a
part ask. `review_curved`'s half has the same shape and refusal, and
belongs with it once its pose is traced.

**Same-base reading against no-run-gate (2026-12-20).** `embed/no-run-gate` head `72682e4ba2` alone, against its merge-base with main, `c91b10709d` (2026-12-13), both in the gate profile with the same scratch probes: the strut reads the same on both: 6/6 `Uncertified { 2v1, 5v3, Edge 7v1, Departure }`, 1,470 certificate splits on that pair over the six poses, and the deepest pair (depth 80) is the same cell at the seam corner, to the bit. The lever is not its cause.

## Traced (2026-12-20, `embed/section-edge-point`, main `820041f762`)

The same scratch logs, the strut's six poses. On the refusing pair, at
cylinder `2v1` cells narrower than 1e-4 around the seam corner, the
cylinder is `Err(Local(None))` in every pair. The site is
`present_chart_in` → `present_curved_as` → `graph`/`graph_read` failing
on both axes (≈10502), the same site as the sphere × torus ring. Here it
is joined by `line_onward` (≈13880: the run along the seam's line from
the vertex does not pass the columns' far end) and the two axes'
`Structural` failures meeting nowhere (≈10373). The plane `5v3` is
`Err(Structural(Vertices([4v1])))` or `Local` in the same cells. 4v1 is
the plane's corner at the strut vertex, which it passes 0.6–0.9 ε off.
