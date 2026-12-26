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
| a closed clamped loop mirrored about its join, the point there, the seed at the farthest point | at every size measured | at none of them, nor with no width |
| the same loop, its ends stated 1e-16 or 1e-13 apart, any seed | at every size measured, 1e-3 to 1e-13 | at none of them (with no width: at 1e-13 apart, from seeds other than the farthest point) |
| 12 open cubics drawn, the point at the start, seed 0.5, boxes 1e-2 and 1e-6 | 12 | 4 |
| the same, 1e-9 | 12 | 6 |
| the same, 1e-10 and under | 12 | 12 |

The second line is a closure that no box shows rather than a search alone: the
two ends tie, and the way between them is the loop.

**Any point about a cut.** Where a foot is found over pieces of a carrier and
folded, a piece whose cut lies within the box of the point leaves its search
open. Drawn on zigzags of branches within the zero, 3,000 boxes a line, the
pieces cut beside the point:

| | main, on at its own foot | here | of those here, a member outside |
|---|---|---|---|
| pieces folded, the zero 1e-9 | 1,563 | 590 | 0 |
| pieces folded, the zero 1e-6 | 1,568 | 594 | 0 |
| one interval, its ends about the zero off, 1e-9 | 2,540 | 1,791 | 0 |
| one interval, 1e-6 | 2,539 | 1,794 | 0 |

In the folds about 2,120 of the 3,000 have a search left open. How many of the
lost ones main had right is not split out.

**How often the suites meet it: never, outside the rows made for it.** A probe
that panics where a certified foot's gap, with its admission's reach, is decided
zero and the reading is left open found none in the fast sets of geom-brep, topo,
sweep and editor-core, and none in geom-brep's box rows of the slow set. In geom
it is in seven rows of `curves::on_carrier`, which build it.
Nor is there one in the slow rows read by name in `editor-core`: the loft rows,
`the_lanes_record_alike_at_the_nominal_interval`'s `cup` and `vessel`,
`asm2a_instantiate` and `sym_9_retry_interval`.

**The cure to look at first.** A member's search can only keep a place that is no
farther than the kept foot's gap from the point. The piece walk knows which
stretch of the carrier is not decided clear of the point, so the reach need hold
that stretch and no more, and where it is one piece about the kept foot the foot
is on again.

Pinned as today's answer:
`curves::on_carrier::rows::a_search_left_open_costs_a_joins_own_foot`.
