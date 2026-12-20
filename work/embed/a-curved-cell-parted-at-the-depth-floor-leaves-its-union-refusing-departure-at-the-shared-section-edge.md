---
id: a-curved-cell-parted-at-the-depth-floor-leaves-its-union-refusing-departure-at-the-shared-section-edge
kind: issue
title: Once the depth floor parts review_curved's and the strut's cylinder cells along a searched direction, their unions refuse Uncertified(Departure) at the cylinder's shared section edge
status: open
opened: 2026-12-10
priority: P1
cost: M
refs: [the-support-test-reads-five-fixed-directions-and-misses-the-one-that-parts-a-curved-cell-from-its-partner, curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented]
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
