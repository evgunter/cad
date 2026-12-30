---
id: a-ring-beside-a-spline-seam-on-a-round-wall-is-not-homed
kind: issue
title: A block's notch that a spline seam crosses on a round wall refuses RingIslandUnread: a ring's readings take no spline edge described on its own wall
status: closed
opened: 2026-12-27
closed: 2026-12-27
pr: 11577
priority: P1
cost: M
refs: [a-split-spline-edges-image-stands-a-turn-from-its-pieces]
---

Found by LATHE and its review, and seen on main `6526a75adc` at 1e-9. The body
ought to build: with a straight seam at 0.7, 2.5, 3.3 or 4 rad every pose below
does.

## Finding

A pin of radius 0.5 and height 1.2 about `z`, its one seam a spline once round
the wall from the angle 0.7 (`pin(0.7, right)` in
`crates/sweep/tests/a_spline_seam_on_a_round_wall_is_cut.rs`), and a block of
`x` in −1.2..−0.3 and `y` in −0.3..0 that enters the wall. Meet, subtract and
union all refuse

```
Join(BooleanJoin(RingIslandUnread { face, kind: Cylinder }))
```

| the block's `z` | right-handed | left-handed |
|---|---|---|
| 0.2..0.4 | builds | builds |
| 0.4..0.6 | builds | builds |
| 0.5..0.7 | refuses | refuses |
| 0.7..0.9 | refuses | builds |

The review's pose, not run here: a pin centred at (0.2, 0.1) of height 1, its
seam turning once from 0.7, and the block −1..−0.1 by −0.2..0.1 by 0.4..0.6.

## Cause

Traced on the right-handed pose at 0.5..0.7. `path_ring_side`
(`crates/topo/src/chord_join.rs`) homes a ring by the paths to it, which need
the arcs of the loop (`run_loop_arcs`). A spline edge gives an arc by
`SplineArc::of_edge` (`crates/topo/src/ring_path.rs`), which takes one described
as the intersection of the face's surface with another. A seam is described on
its own wall (`EdgeDescription::Chart`), so it gives none and the ring is unread.

The arc needs a spline certified on the face's surface. A chart edge on that
surface is so certified. Whether its certificate gives the reader all that an
intersection's does is not weighed.

## What reads it

**PR 11577 cured it on main** (merge fff221fe307): the ring's reader takes a spline edge that is
described on its own wall (`EdgeDescription::Chart` on the face's surface, `CertifiedArc::of_side`,
`crates/topo/src/ring_path.rs`). The edge door certified it there, and the reader asks of an
arc only that it lies on the face's surface within the band.

Run again on main at 19373003e00, all eight poses of the table build all four operations in every
order of the join (352 of 352), and the volumes add up. Four of the poses, both hands at two
heights, are held by
`a_spline_seam_on_a_round_wall_is_cut::a_notch_beside_a_turning_seam_homes_its_rings`.
