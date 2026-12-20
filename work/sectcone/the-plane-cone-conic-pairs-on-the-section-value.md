---
id: the-plane-cone-conic-pairs-on-the-section-value
kind: unit
title: Plane × cone is built on the section value and rides the carried lane; its frame arms retire
status: review
opened: 2026-12-18
priority: P1
cost: H
parent: conic-germ-pairs-rank-by-the-frames-turn-not-the-foot-parameter
branch: sectcone/plane-cone-on-the-value
pr: 9603
---


U3 of the units on `conic-germ-pairs-rank-by-the-frames-turn-not-the-foot-parameter` (survey, 2026-11-21). U1 (PR 7354) and U2 (`the-plane-torus-conic-pairs-on-the-section-value`, PR 9507) are closed. The survey's U3 named three things; the orchestrator cut them (2026-12-18): this unit is plane × cone alone, and deleting the turn lane together with a foot ordering for the germs along a conic edge is U4, filed on the parent when this lands.

**Review tier: single, FULL** (Fable 5.2), as U1 and U2: it rewires the join's partner ordering for everyday pairs. Difficulty letter: M.

## Spec

1. **Survey first.** Find every reader that keeps plane × cone on the frame lane: `pair_section`'s cone arms and closed doors, the section table, `topo`'s `rides_carried`, the germ lanes, `join.rs` frame helpers and `Turn`, `chord_join`'s `section_case`, `glue`. U2's survey (on its closed item) is the pattern.
2. **The poses on the value.** The plane × cone conics (ellipse, parabola, hyperbola branches, the line pair through the apex, the apex point) as the value's components, ordered by foot parameter. A plane through the apex reads the apex node PR 9527 built and PR 9560 reads; where a pose has no component the value can carry, say which and stop at it rather than inventing a frame.
3. **Topo.** Plane × cone rides `GermLane::Carried`. Delete what plane × cone alone kept alive on the frame lane; keep the turn lane itself (U4).
4. **Tests.** Retarget the walk-order and frame rows that pin plane × cone; a golden or frame that moves is re-baselined with its reason (implementer discipline §3). Push a `[render]` commit if demo frames move.

**Coupling:** PR 9560 (`sectcone/join-apex-node`) is landing in `topo` `boolean/{node,vtxfac,zip,join}.rs` and `chord_join.rs`; the mirrored-bar lane works in `topo` `clearance`. Merge main as they land, run `python3 scripts/work.py territory --base origin/main`, and say in the PR how the changes interact.

## Survey (2026-12-18, `sectcone/plane-cone-on-the-value`)

Every reader that kept plane × cone on the frame lane, and what it became:

- `geom-brep` `pair_section`: `Arm::PlaneCone` read the pose `Elsewhere`
  (`ClosedDoor::PlaneCone`, `ClosedSection::PlaneCone`). It now builds:
  `PlaneConePose` over the region ball, its components listed by
  `pair_section/plane_cone.rs` (the ellipse or axis-normal circle a loop,
  the apex's node and four rays for a plane through it, the cut
  generators for a line pair whose apex the region does not hold, the
  tangent generator and the apex touch unminted, each open-conic branch
  an open component with no carrier, `NoCarrier::Parabola` /
  `Hyperbola`). `ClosedDoor::PlaneCone`, `DoorReach::region` and
  `SectionPick::Line` are gone.
- `topo` `section_table.rs`: its own plane × cone map
  (`SectionTable::plane_cone`, `ApexLines`, `holding_plane_cone`) is gone;
  the pair is `held` and `carried` like every other.
- `topo` `glue.rs`: `PLANE_CONE_PAIRS` and its read block are gone.
- `topo` `join.rs`: `rides_carried` carries `PairPose::PlaneCone` but an
  open conic (`open_conic_pose`). Gone: `germ_loops`, `apex_line`,
  `line_of`, `pair_reading`, `plane_and_cone`, `pk_section`, `PkSection`,
  `pk_germ_frame`, `frame_lever`, `frame_reading`, `surface_pair_reach`,
  `cone_reach`, `cone_extent_reach`, `FrameExtent::Cone`,
  `UNCOVERED_WALL`, `section_refusal`, `FrameError::OpenConic`, and
  `germ_branch`'s plane × cone arm. `frame_extent` is infallible.
- `topo` `vtxfac.rs`: `apex_germ_on_a_line` is gone; a pierce at the
  apex of a plane through it reads the node (`node::apex_node`,
  `apex_arc`, PR 9560's path), as a curved partner's does.
- `topo` `offset_derive.rs` and `geom-brep` `route_pose`: read
  `plane_cone_section` at their edge's reach, as before, not over the
  value's ball (an overstated lever; `replace_face`'s
  `a_line_edges_pose_is_read_at_its_endpoints_not_its_ball`).
- `topo` `ops::pair_verdict`: certifies plane × cone on the
  certificate's own classifier, as before it was held
  (`the-certificate-reads-a-held-plane-cone-pair-on-its-own-classifier`).
- Kept: `chord_join::section_case` reads `plane_cone_section` at the
  cone face's reach for the plane wall lane (an open conic's germs, and
  splitting), and `Turn`/the turn lane for plane × plane and two cones
  through one apex (U4).

## Left out, and the rows (2026-12-19, PR 9603)

Where the value stops on the pair: a parabola or hyperbola branch is
listed with no carrier (`NoCarrier::Parabola` / `Hyperbola`), its carry
refuses by name, and its germs ride the plane wall lane and refuse
`GermSectionOpenConic` at the frame read
(`shell/doors-that-read-the-plane-cone-section-do-not-carry-its-open-conic`).
A plane × cone pair whose reading over the region refuses is held off
the value too and rides the plane wall lane, whose chord reads the pair
at the cone face's reach (`join::held_off_the_value`; a frustum clear of
its apex, whose region holds the apex). A vertex pair at a line pair's
apex node reads its germs off the node's arcs (`insert`, as `vtxfac`'s
pierce does). Filed here:
`the-certificate-reads-a-held-plane-cone-pair-on-its-own-classifier`
(P3), and (2026-12-20) `a-box-face-through-a-frustums-virtual-apex-reads-a-hyperbola-over-the-region-at-1e-12`
(P1): the region's reading sees a hyperbola where the face's reach sees the
line pair, and the union refuses at 1e-12 where main builds (closed by the
fix pass, below). U4 (the turn lane's deletion, a foot ordering for germs
along a conic edge) finds plane × cone germs along a conic edge on the turn
lane: they read their edge's own frame (`join::germ_section_loops`'s
`along_edge_conic`), as every pair's do (the review's probe mutant there
turns sweep `cone_operand_rows::a_tangent_plane_refuses_and_a_sector_on_the_cone_face_builds_where_it_certifies`
red). No plane × cone germ inside both faces reaches it.

Rows: the poses both ways and placed on an oblique axis with the apex
moved (`geom-brep` `a_plane_against_a_cone_is_built_on_the_section_value`,
the node's rays, senses and `above` among them); the carried lane in
`topo` (`plane_cone_carried_rows`, also placed); the foot order and the
split's walk order on a cone's ellipse and circle (`join_walk_order_rows`).
The apex node readers (`vtxfac`'s pierce, `insert`'s vertex pair) and
the refused reading's lane are seen only by slow-set sweep rows
(`a_cone_apex_on_a_plane_through_it`, `a_cone_apex_meets_a_vertex`,
`a_cone_apex_on_an_edge`, `a_plane_moved_to_a_cone_apex`).

## Fix pass (2026-12-20, PR 9603, on the review of `8c4393a13f`)

The single FULL review found the virtual-apex refusal wider than filed:
a region holding a cone's virtual apex, the plane within ε of it and the
far branch past ε refused at every ε where main builds. Direction 2: a
germ inside both faces of a pair held off the value is read at the cone
face's reach (`join::line_pair_at_the_face`), where the line pair is a
straight locus, and its straight partner must lie on its own line
(`join::partners`). The held value still reads the region's conic there
(`join::held_off_the_value`'s doc). Rows: `a_plane_moved_to_a_cone_apex`'s
two virtual-apex rows. Direction 1 filed:
`the-plane-cone-value-reads-a-virtual-apex-pair-over-the-region-not-the-face`
(P1). Also: `within_span`'s line branch reads only a ray from a node;
rows for a loop and an apex touch clear of the region, the node's normal
sense and the section's lever; the near-tangent radius-1e4 ball filed
(`a-plane-through-a-cone-apex-near-tangency-over-a-wide-ball-lists-two-open-cuts-and-no-node`, P3).
