---
id: the-debug-coverage-runs-out-of-cells-beside-a-crossing-near-the-generator-at-1e-12
kind: issue
title: The march's debug coverage check runs out of cells beside a cone's crossing near the generator at ε 1e-12
status: open
opened: 2026-12-18
priority: P3
cost: M
---


Filed from `the-r3-march-ends-no-branch-at-a-crossing-tangency` (PR 9559), measured on its probes at ε 1e-12 (runs 50179835562 and, instrumented, 50189150088).

The rod of radius `½` tangent from inside to the 45° cone about `z` at `(0, ½, ½)`, its axis at `60°` to `x` toward the generator through that point, crosses the cone there. Its two section lines meet at a narrow angle (the relative form's determinant is a quarter of the axis-along-`x` pose's). At ε 1e-9 and 1e-6 its arcs are carried to the crossing (`cone_pair_section.rs` `a_crossing_near_the_generator_is_carried_to_it`). At ε 1e-12, `ssi::march_cone_ruled`'s debug assertion on `ruling::coverage` fires. The walk stops at depth `12`, in the cell `[1.04987, 1.04989]` of the ruling angle beside the crossing, having read its whole budget: `1 477 888` cells, `COVERAGE_CELLS_PER_BOX = 128` times `11 546` tube boxes. That is the checker's budget, as PR 9527 found for the apex, not a reading that a meeting lies outside every tube. Nothing shows a missed component. The row skips the pose at 1e-12.

Open: whether the coverage should read a node's march cube as a tube, which settles every meeting inside it at once, or should budget the cells by the boxes beside a node.
