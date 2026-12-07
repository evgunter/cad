---
id: a-planes-four-walls-at-one-vertex-are-read-by-no-presentation
kind: issue
title: A plane face pinched at a vertex on its shared curve, both sectors on the curve's one side and two straight walls beside it there, is read by no presentation, so a wall and a cap sharing two arcs of one ellipse refuse at Interval at the both-stuck return
status: dispatched
branch: embedchart/plane-four-walls
opened: 2026-12-03
priority: P2
cost: H
refs: [a-corner-whose-two-edges-are-both-on-the-shared-cell-is-read-on-no-chart, a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run, two-rims-tangent-at-a-vertex-alone-are-split-to-the-depth-floor-not-refused-second-order]
---

## Finding

Left by `embedchart/both-shared` (the both-shared corner unit), which read the
corner of two shared arcs on the partner's side. Re-measured and traced on
main `55ffcb561e` by `embedchart/plane-four-walls`
(`origin/embedchart/plane-four-walls-measure`: the census door, `TMP_PFW`
naming an unread corner's walls, `TMP_PFW2` each departure by depth,
`TMP_READON` reading on past a refusal; dev profile at opt-level 1).

Witness: the `Interval` half of
`self_intersection_proves_injectivity::a_wall_and_a_cap_sharing_two_arcs_of_one_ellipse_hold`,
the union of a rod cut by a slanted plane and a prism whose edge lies on the
rod's wall and runs out through the cut. All 10 poses refuse
`Uncertified { Departure }` at depth 0, at `departure`'s both-stuck return.
The cylinder is stuck at the vertex `V` (its two shared arcs are not
confirmed one conic on a periodic chart,
`a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run`),
and the cap is stuck there by `beside_curve`'s unread corner. `f64` holds in
every pose.

The cap holds four walls at `V`: the two arcs of the cut's ellipse, both
shared with the wall, meeting at a straight angle, and the two lines where
the prism's faces leave the cap, not shared. The prism's corner touches the
rim at `V` from inside, so the cap is pinched there: its loop passes `V`
twice, in two sectors of about 45°, each one arc and one line. **Both
sectors lie inside the ellipse, on one side of the shared curve.** The two
lines leave `V` strictly into that side. `corner_read` and `corner_of` take
two walls and `beside_wall` three, so `unread_corners` types `V`
`Structural` at once. Routed to the both-shared reading, that reading's
step 1 (`graph_beside`: every wall in reach strictly on the run's face side)
refuses the lines, which meet the run at `V`.

The earlier reading here, that the sectors lie on both sides of each shared
curve, was read from the rims' geometry. It holds there (the outer cap at
the crossing has a cusp sector between the tangent rims and a quarter
sector), but that witness does not refuse here. In
`sheets_part_on_slanted_rims::rims_crossing_on_tangent_walls_build_every_op`
the four-wall plane is unread in every refused ask, yet each of its pairs is
certified by the carrier arm once the partner is presented. That witness's
18 refusals are second-order contacts at a vertex shared alone, now
evidence on `two-rims-tangent-at-a-vertex-alone-are-split-to-the-depth-floor-not-refused-second-order`.

## A reading, not landed

On `embedchart/plane-four-walls` (`0444907368`): a wall beside the curve
read that is straight in the chart and ends at the corner's vertex is told
by how it leaves the vertex, not by `graph_beside`. This is `leaving`, the
test the corner's other edge already takes, generalized as `leaving_edge`:
its height over the graph is zero at `V` and rises strictly toward the face
over every column `R` holds. On the one-run arm the wall is read against the
curve up to `V`, or against the next edge past it, by which way it advances
along the columns (`beside_leave`, `Onward::slope`). `beside_wall` takes a
corner of two with two walls beside as it takes one with one, and
`unread_corners` no longer types such a vertex (`beside_read`). Every other
reading is unchanged.

With it the cap is presented, as the run through `V` over its two shared
arcs, and the witness still refuses in all 10 poses, now at the depth floor.
The cylinder stays stuck, and the cylinder's carrier signs no piece of the
cap's run zero (`sign_on` is `None` on every piece). So this row turns
nothing alone. It waits for the sibling row, and lands with or after it.

A prototype that also left a curved wall ending at `V` untold turned every
pose. That reading admits the other shared arc beside the first one's
continuation, which at `Interval` is not decided to lie on it (the sibling
row's gap), so it was unsound, and the turn is not this reading's.

## Priority

P2. The verb is a plain union, but the geometry is a contact by
construction (a prism edge laid along the wall's ruling, through the cut's
rim). It refuses at `Interval` only, and it refuses first on the sibling
row, which this row cannot turn alone.
