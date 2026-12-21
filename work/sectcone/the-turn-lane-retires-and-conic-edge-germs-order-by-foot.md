---
id: the-turn-lane-retires-and-conic-edge-germs-order-by-foot
kind: unit
title: The frame lane's turn ordering retires: the germs along a conic edge, plane × plane and two cones through one apex order partners by foot parameter
status: dispatched
opened: 2026-12-21
priority: P1
cost: H
parent: conic-germ-pairs-rank-by-the-frames-turn-not-the-foot-parameter
branch: sectcone/turn-lane-retires
---


U4 of the units on `conic-germ-pairs-rank-by-the-frames-turn-not-the-foot-parameter`. U1 (PR 7354), U2 (PR 9507) and U3 (PR 9603) are closed; this is the last unit, and landing it closes the parent ("the frame lane's turn ordering is gone").

**Review tier: dual** (orchestrator, 2026-12-21): it retires the ordering every remaining conic germ uses, a broad change that is hard to undo, and U3 needed two fix passes. Difficulty letter: H.

## Spec

1. **Survey first.** After PR 9603 the turn ordering (`Turn::facing`, `germ_arm`, `travel`, `turned_past`, `off_conic_slack`; `bool_join_arc_ahead` / `_travel` / `_clear` / `_slack`) serves plane × plane (a line by construction), two cones through one apex (rulings through it) and the germs along a conic edge (`along_edge_conic`, `germ_branch`'s `Only` lane), plane × cone's among them. PR 9603's body, "What U4 will find", is the starting map; confirm it and find any other reader.
2. **Foot ordering for each.** A germ along a conic edge orders partners by foot parameter on the edge's own carrier (it has no face-pair section). Plane × plane and the apex rulings order on their line's parameter. Where a pose has no carrier the foot can be read on, stop there with a typed refusal and file it rather than keeping a frame.
3. **Delete the turn lane.** Remove the frame lane's ordering and its predicate names once nothing reads them; keep PR 9603's typed refusal on an open conic (`plane_cone_carried_rows::a_pose_that_carries_nothing_refuses_typed`) and the line pair's straight read (the two virtual-apex rows). The retirements the parent names (SECTTAIL's two travel-slack rows, FLUSH's `conic-germs-pair-order-is-unargued`) are closed with the change if it settles them; otherwise say why.
4. **Tests.** Retarget the walk-order and frame rows; a moved golden or frame is re-baselined with its reason. Generic poses (oblique axes, moved apexes, every operand order), ε 1e-6, 1e-9, 1e-12.
