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

## Survey (implementer, 2026-12-17)

What kept plane × torus on the frame lane, every pose the value reads
closed: `ClosedDoor::PlaneTorusClosed` (the value read the pose
elsewhere), the section table's own `plane_torus` map of that door's
reading, and in `topo::boolean::join` `face_pair_section_loops` →
`pt_germ_frame` → `plane_torus_frame` (the two-loop frame,
`SectionLoops::Two` and its `branch_at` read `bool_join_section_loop`),
`germ_branch`'s plane × torus arm and the `SectionPick::Positive` /
`Negative` picks it minted, which `chord_join::section_loop` and the
`branch` field of `SectionCtx` / `JoinLane::BoolPlanar` carried to the
chord. `rides_carried` already named `PairPose::PlaneTorus`; `glue`
holds nothing of the pair's own; `conic_section_frame_at` desyncs any
pair the value builds. `offset_derive::closed_candidates` read the
closed door's `ClosedSection::PlaneTorus`, the same curves its `listed`
reads off a built section.

Kept, not this unit's: the split lane's torus arm of
`chord_join::section_case` (`SectionCase::Loops`, `LoopSplit`,
`chord_section_loop`) and `KindArm::PlaneWall` for a torus, which the
split lane and the germs along an edge read (U3's); the section
certificate's own plane × torus rows (`section_cert::classify_known`),
a guard and no join lane; the direct `plane_torus_section` readers in
`offset_axial` and `ring_path`.

## What moved

- `geom_brep::pair_section` builds every plane × torus pose. A closed
  pose lists the closed form's curves as `ClassCarrier::Closed` loops
  winding about the torus (the meridian, concentric or spiric pair);
  the cap's tangent circle is one `ClassCarrier::Tangent` loop under
  `pt_cap_gap`'s decided tangency (`plane_torus_section_read` hands
  the cap gap's margin up); past the cap the section is empty.
  `ClosedDoor::PlaneTorusClosed` and `ClosedSection::PlaneTorus` are
  gone, and `ClosedDoor` holds no scalar.
- The carried lane takes a spiric oval: `PairSection::seat` and
  `chord_join::carried_chord_spec` read its parameter as an angle, as
  a circle's.
- `topo`: the table's `plane_torus` map, `SectionLoops` (now
  `SectionLoop`, one loop), `pt_germ_frame`, `plane_torus_frame`,
  `SectionPick::{Positive, Negative}`, the chord's `branch` plumbing
  and `torus_frame_rows` retire. Rows: the walk-order rows hold a
  meridian and a concentric circle in foot order and walk order
  (`join_walk_order_rows`), `plane_torus_carried_rows` holds every pose
  in the table and no frame read of it, and the geom-brep row
  `a_plane_torus_closed_pose_is_built_on_the_section_value` lists every
  closed pose both ways and carries and seats it with no lane.
