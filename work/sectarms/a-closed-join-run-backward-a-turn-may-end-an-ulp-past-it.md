---
id: a-closed-join-run-backward-a-turn-may-end-an-ulp-past-it
kind: issue
title: A closed join run backward by a turn may start an ulp more than a turn before its end, and its view refuses
status: open
priority: P2
cost: M
opened: 2026-12-26
---

Found by the second review of PR 11224 (random Booleans against main).

## What happens

A closed join on a periodic carrier runs once round: its far end is
`t1 − T` where it runs backward (`crates/topo/src/boolean/edge_join.rs`,
`let tx = match (join.closed, carrier.period())`). The edge is then the
span `[t1 − T, t1]`, and `t1 − T` is rounded once. Where the rounding
moves it down, the span is a turn and a part of an ulp long. The clamped
view's test (`PeriodicNurbs3::admits_view`,
`crates/geom/src/curves/periodic_nurbs.rs`) asks `s1 <= s0 + T` or
`b <= a + T`, each read in one rounding of the sum, and both say no. So
the operation refuses
`Euler(DescriptionUncertified { error: PeriodicView(Span { .. }) })`.

Two spans that refused, each of period 1, where `b − 1.0 == a` to the bit
and `a + 1.0 < b`:

| Pose | ε | span asked |
| --- | --- | --- |
| the common part of a cylinder (radius 0.553, half-height 1.038) and a slimmer one (0.120, 1.893), on PR 11224's head | 1e-9 | `(-0.5680236121177527, 0.4319763878822474)` |
| the common part of a ball (0.810) and a torus (0.694, 0.169) 23 mm off a tangency, on main `590ae90d2c` | 1e-6 | `(-0.6840151638083611, 0.3159848361916389)` |

Which pose meets it follows the last bits of the vertex's parameter, so a
change to how a section is fitted moves it from pose to pose.

## What would close it

The view's test could read a whole turn as any of the roundings its span
may be written by: `b − T <= a` beside the two sums. Or the join could
store the end that its own view admits. A row on the first span above, at
`admits_view`, is red today.
