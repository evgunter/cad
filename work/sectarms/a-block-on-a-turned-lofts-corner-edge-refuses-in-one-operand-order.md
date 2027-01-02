---
id: a-block-on-a-turned-lofts-corner-edge-refuses-in-one-operand-order
kind: issue
title: A block whose side holds a turned loft's corner edge refuses with the loft first, and in both orders where the side parts the walls
status: open
opened: 2026-12-29
priority: P2
cost: M
---

A degree-1 loft of two squares, half-width 1 at z = 0 and 1.5 at z = 2, the
second turned 20° from the first. A block runs along x from -1 to 3, z from
0.5 to 1.5, y from 0 to a slanted side that holds the loft's first corner
edge. Measured at `c9f14eeb245`, where `slit::chart_beside` reads spline
carriers, at eps 1e-9, 1.37e-12 and 1e-6.

| The foot turned by | The side and the walls at the edge | Loft first | Block first |
| --- | --- | --- | --- |
| 35° | both clear of it, on one side | `Join(RingIslandUnread { kind: Nurbs })` | builds, right volumes |
| -20° | one on each side | `GermSectionUnbuilt`, 200,000 search cells spent; `Escalated`, `PierceCurvature` at 1e-6 | the same |
| 0° | it holds the loft's foot edge too, so one wall's control point is on it | builds, right volumes | builds, but the block less the loft: `SideTurns` |

At 0° and eps 1e-6 all six escalate `PierceCurvature`: the wall's bend reads
6.7e-6 against a band from 1e-6 to 1e-5. The `SideTurns` is
`a-wall-that-keeps-to-one-side-refuses-by-its-control-points`'s: a height of
zero among positive ones is a mixed row there.

A wedge whose side holds the corner edge of a loft that does not turn builds
in both orders. Every answer that comes back is at the volume that an integral
of the clipped section gives.

Pinned by the last three rows of
`crates/sweep/tests/a_block_whose_side_holds_part_of_a_lofts_rim.rs`.

P2 and not P1: no body is wrong, and at 35° the other operand order answers.

Not traced: which ring the wall does not read with the loft first, and
whether that is the ring of
`a-brick-through-a-lofts-corner-edge-leaves-a-ring-the-wall-does-not-read`;
where the section's search spends its cells.

## 2026-12-31: at 35° the loft first builds since PR 12111

(GREEN lane B, round 16.) Since SECTARMS's PR 12111 (`b1915d886bf`, "A touching pair speaks for the rays that both its sectors hold") the 35° foot builds with the loft first too, each answer at its integral's volume: the loft less the block, the union and the common part. It turned `a_block_on_a_turned_lofts_corner_edge_builds_with_the_block_first` red in the 12-30 nightly (first parent `ea04d42367a` refuses `Join`), and the row is re-blessed to hold all six answers. The -20° and 0° rows of the table are as they were, so this row stays open for them.
