---
id: a-curved-cell-parted-at-the-depth-floor-leaves-its-union-refusing-departure-at-the-shared-section-edge
kind: issue
title: Once the depth floor parts review_curved's and the strut's cylinder cells along a searched direction, their unions refuse Uncertified(Departure) at the cylinder's shared section edge
status: closed
opened: 2026-12-10
closed: 2026-12-21
priority: P1
cost: M
refs: [the-support-test-reads-five-fixed-directions-and-misses-the-one-that-parts-a-curved-cell-from-its-partner, curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented]
pr: 9703
branch: embed/strut-departure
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

## The strut's cause (2026-12-20, `embed/strut-departure` at `4de44b4752`)

Traced with scratch logs (presentations at `first_order`, every
`Local(None)` site, `graph_read`'s `None` exits, `leaving_edge`,
`line_onward`), gate profile (dev, opt-level 1), the six poses one at a
time. This supersedes the section above where they differ.

**The pair.** The union's topology at pose 0 (tilt −0.4, +0.9 ε):

- Face `2v1` is the cylinder's wall, and `5v3` is the brick's top.
- Edge `7v1` is the wall's section by the top, an `Ellipse` from `5v1`
  to `4v1`.
- At `4v1` three edges of the wall meet: the seam `2v1` (a `Line`, the
  wall on both sides), the bottom arc `3v1` (`Circle`, wall and disc
  `6v1`) and `7v1`.
- On the top, `4v1` is the tip of the hole's D: the arc `7v1` and the
  chord `10v1` (`Line`, top and disc) meet at about 26°, so the top's
  corner there is reflex (334°).
- `4v1` is 0.9 ε below the top's plane (0.6 ε at the other tilts).

Every refusing split is a cell of `2v1` holding `4v1` against a cell of
`5v3` holding it. At the deepest (pair depth 78) both faces read
`Err(Local(None))`.

**Why `Departure`, at every depth.**

1. *The wall*, read along `7v1` through its corner at `4v1`
   (`present_curved_as` → `graph` → `graph_read`'s corner arm →
   `leaving` → `leaving_edge`, `injective.rs:13804`): the corner's other
   edge, the seam, must start at the curve's point at the vertex
   (`on_vertex`, `injective.rs:12198`).
   - That point lies `(Δu, Δv)` = (1.67e-10, 9.48e-10) off the vertex's
     chart point at ±0.9 ε, and (3.01e-10, 7.23e-10) at −π/4, +0.6 ε.
     The chart speeds are 1.
   - `on_vertex` levers each axis's gap by the chart's speed and decides
     their **sum** against the band (`injective.rs:12200`): 1.115e-9 and
     1.024e-9, past ε. The gap's length is 0.96 ε and 0.78 ε.
   - So `leaving_edge` is `None`, `graph_read` is `None` on both axes,
     and the wall is `Local(None)` (`injective.rs:10704`).
2. *The top* is unpresented at its reflex tip. Over `U` the arc and the
   chord run back along each other. Over `V` the chord is flat to 2e-9
   (the tilt is about `x`, the plane chart's `u`), so `line_onward`'s
   run never passes the columns' far end (`injective.rs:14129`). What
   reads a reflex tip is `notch_apart` (`injective.rs:21128`), and it
   needs the partner presented.
3. With both `Local`, `first_order` splits on the departure arm
   (`injective.rs:20923`). The gap is a fixed distance at the vertex,
   so no smaller cell changes it. The walk splits to the depth floor and
   refuses `Uncertified { 2v1, 5v3, Edge(7v1), Departure }`.

**The deciding layer** is the presentation's ε concession at a corner's
vertex, `on_vertex` (`SELF_INTERSECTION_CORNER_VERTEX`), and how it
turns a chart gap into metres. The walk, the separators and the top's
reflex reading are not.

**Shown, scratch switch, never committed.** With `on_vertex` deciding
the root of the levered squares (`powi(2)`) instead of the sum, all six
poses read `Embedded`. Pose 0's deepest wall/top split is then at depth
19, against 78.
- Across the whole `injective::` module the switch reds one row,
  `presentation_rows::a_diagonal_gap_on_a_skewed_spline_chart_is_metred_by_the_sum`
  (`injective.rs:37366`), whose doc says the root holds "only on an
  orthogonal chart".
- The sum was introduced for that spline chart (commit `eecd9223ab`,
  2026-12-09). Before it, `on_vertex` decided the root on every chart.
- A switch squaring with `*` instead of `powi(2)` poisons every exactly
  zero gap: the product's lower bound rounds below zero and `sqrt`
  degrades to `Trv`. It reds 56 rows.

`review_curved`'s `A ∪ B` refusal (plane `1v1` against cylinder `6v1`
at `Edge(1v1)`) did not move under the switch, as read on 2026-12-20.
That refusal is gone: see the section below.

## Closed (2026-12-21, PR 9703)

`on_vertex` now measures a corner's vertex gap by the first fundamental
form: the length of `Φ_u·d_u + Φ_v·d_v`, with the chart's partials
enclosed over the rectangle, its upper end decided. That bounds
`√(dᵀ G d)` from above wherever the segment lies in the rectangle. It
is exact on a plane's chart, and on a curved chart it tends to the true
length as the rectangle narrows. It no longer sums the two axes'
levered gaps.
- The strut's pin is now
  `a_split_through_a_wrap_edges_vertex::the_strut_unions_are_embedded_through_their_seam_vertex`.
  All six poses are `Embedded`, at ε 1e-6, 1e-9 and 1e-12.
- `review_curved`'s unions no longer refuse either. At the PR's head all
  four verdicts read `Embedded` (`lb` 0.04 and 0.4, `A ∪ B` and
  `B ∪ A`), under the new measure and under the sum alike, so the
  vertex gap's measure is not what moved them. Their pin,
  `review_curved_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor`,
  is red on this branch and on main. That red is GREEN's open
  `main-red-review-curveds-union-now-embeds-where-its-departure-pin-refuses`,
  and this PR leaves it there.
- Nothing this item names still refuses.
- The case where the other edge's end lies past the rectangle's side is
  filed as
  `a-corners-vertex-gap-past-its-rectangles-side-is-read-with-the-rectangles-partials`.
