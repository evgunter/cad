---
id: a-crossing-tangent-within-the-band-names-no-ray-of-its-node
kind: issue
title: A cone and a rod tangent within the band and not at it: their crossing's arcs name no ray of its node, so a boolean of them answers JoinDesync
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by the review of PR 11072 (`briefs/reports/review-pr-11072.md` on `scalar/briefs`, finding 4), on main and on that PR alike. The booleans below were run on the PR's branch.

**What a user gets.** A cone body and a rod body, both legal, whose sides are tangent to within the band and not exactly: union, intersection and subtraction answer `BooleanError::JoinDesync { what: "a marched arc's end names another ray than its tube's last box's sector" }`. A desync names a broken invariant of the kernel, and nothing here is broken but the reading.

**The poses**, ε 1e-9. The cone `K` of `crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs` (apex `(0, 2, 0)`, half-angle `atan ½`) and its rod of radius 0.2, tangent at `(½, 1, 0)` from inside, moved off the tangency along the cone's normal there. The rod's axis is turned by `θ` from `z` toward the generator in the tangent plane. Six runs each (the three operations, both orders):

| rod moved by | `θ` 0 | `θ` 0.6 |
|---|---|---|
| 0 | 6 build, tier 3 passes | 6 build, tier 3 passes |
| +0.4 ε | 6 build, tier 3 passes | 6 `JoinDesync` |
| −0.4 ε | 6 build, tier 3 passes | 6 `JoinDesync` |
| +0.8 ε | 6 escalate `RulingRead::Tangency` | 6 escalate `RulingRead::Tangency` |

On the section alone (the review): four other cone and rod pairs (half-angles 0.785, 0.4636, 0.3 and 1.2, the rod's axis 0.9 to 1.5 rad off the generator), at ±0.4 ε in both orders, build with their node, and `PairSection::carry` answers the desync in all 16. At a gap of 0 all 8 carry.

**Where it is raised.** `carried_node_ends` (`crates/geom-brep/src/pair_section.rs`) asks `spline_implicit::named_ray` for the ray an arc's end names, and turns every refusal of it that is no escalation into this desync. `named_ray` refuses `Pinched` where no ray's sector holds the tube's last box, or where that sector is not the one the carrier's end tangent is nearest.

**Why, by reading and not measured.** Off the tangency the section has no node: the two arcs pass each other at a small distance and turn away. The listing gives a node all the same, since the ceiling reads `Zero` there, and the march ends its arcs at the point of the zero its box proves. The last box and the end tangent are then of an arc that does not run into the point along either of the node's lines.

**What would close it.** Either the reading names the ray for a crossing the band admits (the section's own claim is that the pair is tangent within it), or the carry escalates, naming the tangency, where the arc's end is not told from a pass beside the node. A cone against a cone was not tried.
