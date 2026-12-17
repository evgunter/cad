---
id: the-plane-torus-conic-pairs-on-the-section-value
kind: unit
title: Plane × torus is built on the section value and rides the carried lane; its frame arms retire
status: dispatched
opened: 2026-12-17
priority: P1
cost: H
parent: conic-germ-pairs-rank-by-the-frames-turn-not-the-foot-parameter
branch: sectcone/plane-torus-on-the-value
---


U2 of the three units on `conic-germ-pairs-rank-by-the-frames-turn-not-the-foot-parameter` (survey, 2026-11-21). U1 (`the-plane-and-sphere-conic-pairs-on-the-section-value`, PR 7354) is closed; U3 (plane × cone, then deleting the turn lane, and a foot ordering for the germs along a conic edge) follows this one.

**Review tier: single, FULL** (Fable 5.2). Same pattern as U1, which rewired the join's partner ordering for everyday pairs: believing it takes more than reading it. Difficulty letter: M.

## Spec

1. **Survey first.** `pair_section`'s `Arm::PlaneTorus` already builds a tilted pose's loops (`pair_section/plane_torus.rs`) and reads the C5 axis rows (`PtStance::Closed`: a plane holding the axis, square to it, or parallel to it short of the inner equator) `Elsewhere` through `ClosedDoor::PlaneTorusClosed`. Find every reader that keeps plane × torus on the frame lane: `topo`'s `rides_carried`, the germ lanes, `join.rs` `conic_section_frame_at` and `Turn`, `chord_join`'s `section_case`, `glue`.
2. **The closed poses on the value.** Build the axis poses' circles as `ClassCarrier::Closed` components from `crate::plane_torus_section`, as U1 did for the plane × sphere circles; the tangent poses as the value's tangent reading. If a closed pose has no component the value can carry, say which and stop at it rather than inventing a frame.
3. **Topo.** Plane × torus rides `GermLane::Carried`, ordered by foot parameter (`along_sign`'s foot branch). Delete what plane × torus alone kept alive on the frame lane. Keep the turn lane itself: plane × cone and the germs along a conic edge still use it (U3).
4. **Tests.** Retarget the walk-order and frame rows that pin plane × torus; a golden or frame that moves is re-baselined with its reason (implementer discipline §3). Push a `[render]` commit if demo frames move.

**Coupling:** `the-lily-lanterns-weld-still-refuses-at-the-interior-loop-guard-at-1e-6` (lane `sectcone/lantern-weld`) and `the-r3-march-ends-no-branch-at-a-cone-node` (lane `sectcone/r3-node-exit`) are live in `pair_section` and `join.rs` at the same time. Run `python3 scripts/work.py territory --base origin/main` and say in the PR how the changes interact.
