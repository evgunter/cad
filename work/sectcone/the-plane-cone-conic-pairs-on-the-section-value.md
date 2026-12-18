---
id: the-plane-cone-conic-pairs-on-the-section-value
kind: unit
title: Plane × cone is built on the section value and rides the carried lane; its frame arms retire
status: dispatched
opened: 2026-12-18
priority: P1
cost: H
parent: conic-germ-pairs-rank-by-the-frames-turn-not-the-foot-parameter
branch: sectcone/plane-cone-on-the-value
---


U3 of the units on `conic-germ-pairs-rank-by-the-frames-turn-not-the-foot-parameter` (survey, 2026-11-21). U1 (PR 7354) and U2 (`the-plane-torus-conic-pairs-on-the-section-value`, PR 9507) are closed. The survey's U3 named three things; the orchestrator cut them (2026-12-18): this unit is plane × cone alone, and deleting the turn lane together with a foot ordering for the germs along a conic edge is U4, filed on the parent when this lands.

**Review tier: single, FULL** (Fable 5.2), as U1 and U2: it rewires the join's partner ordering for everyday pairs. Difficulty letter: M.

## Spec

1. **Survey first.** Find every reader that keeps plane × cone on the frame lane: `pair_section`'s cone arms and closed doors, the section table, `topo`'s `rides_carried`, the germ lanes, `join.rs` frame helpers and `Turn`, `chord_join`'s `section_case`, `glue`. U2's survey (on its closed item) is the pattern.
2. **The poses on the value.** The plane × cone conics (ellipse, parabola, hyperbola branches, the line pair through the apex, the apex point) as the value's components, ordered by foot parameter. A plane through the apex reads the apex node PR 9527 built and PR 9560 reads; where a pose has no component the value can carry, say which and stop at it rather than inventing a frame.
3. **Topo.** Plane × cone rides `GermLane::Carried`. Delete what plane × cone alone kept alive on the frame lane; keep the turn lane itself (U4).
4. **Tests.** Retarget the walk-order and frame rows that pin plane × cone; a golden or frame that moves is re-baselined with its reason (implementer discipline §3). Push a `[render]` commit if demo frames move.

**Coupling:** PR 9560 (`sectcone/join-apex-node`) is landing in `topo` `boolean/{node,vtxfac,zip,join}.rs` and `chord_join.rs`; the mirrored-bar lane works in `topo` `clearance`. Merge main as they land, run `python3 scripts/work.py territory --base origin/main`, and say in the PR how the changes interact.
