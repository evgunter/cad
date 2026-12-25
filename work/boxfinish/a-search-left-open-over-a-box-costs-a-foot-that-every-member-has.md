---
id: a-search-left-open-over-a-box-costs-a-foot-that-every-member-has
kind: issue
title: A search left open over a box costs the foot that every member has
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Where a foot's search does not settle over a box, a member's may, at a place that
nothing says. So nothing is said of any member's foot (`Foot::unknown`,
`crates/geom/src/curves/on_carrier.rs`), and the box is on at no foot by its gap,
even at one whose gap is zero at every member. The walk then answers
(`CarrierRead::OnRestarted`) where the member is on at its own foot, so the two
part on the record, and where the search stays open at every size the leaf is
never certified.

**Measured**, cubics and their point moved by one parameter:

| the pose | on at its own foot on main | here |
|---|---|---|
| a closed clamped loop mirrored about its join, the point there, the seed at the farthest point | at every size | at none, nor with no width |
| the same loop, its ends stated 1e-16 or 1e-13 apart, any seed | at every size | at none (with no width: at 1e-13 apart, from seeds other than the farthest point) |
| 12 open cubics drawn, the point at the start, seed 0.5, boxes 1e-2 and 1e-6 | 12 | 4 |
| the same, 1e-9 | 12 | 6 |
| the same, 1e-10 and under | 12 | 12 |

The second line is a closure that no box shows rather than a search alone: the
two ends tie, and the way between them is the loop.

The count over the suites is being taken.

**The cure to look at first.** A member's search can only keep a place that is no
farther than the kept foot's gap from the point. The piece walk knows which
stretch of the carrier is not decided clear of the point, so the reach need hold
that stretch and no more, and where it is one piece about the kept foot the foot
is on again.

Pinned as today's answer:
`curves::on_carrier::rows::a_search_left_open_costs_a_joins_own_foot`.
