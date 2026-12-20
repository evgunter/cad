---
id: a-box-face-through-a-frustums-virtual-apex-reads-a-hyperbola-over-the-region-at-1e-12
kind: issue
title: A box face through a frustum's virtual apex reads a hyperbola over the operation's region at 1e-12, so the union refuses GermSectionOpenConic where main builds
status: closed
opened: 2026-12-20
priority: P1
cost: M
closed: 2026-12-20
---


Found by PR 9603 (U3, `sectcone/plane-cone-on-the-value`) on its ε probe at 1e-12, slow set (head `b5f3741b03`, branch `plane-cone-on-the-value-probe33`, run 50655568069). Main `12dd46912b` passes the row at 1e-12 on the same probe (run 50655574697). The default ε and 1e-6 runs of both pass it (the row stands down at 1e-6).

## What

`crates/sweep/tests/a_plane_moved_to_a_cone_apex.rs`
`a_box_face_through_a_virtual_apex_builds_every_op` (slow set), at 1e-12:

    apex at -0.3, start 7.258079724557742e-11 (its own nappe 8.380913404565955e-17),
    frustum ∪ box: wanted Body(32.7088218409731, 3.2708821840973106e-8),
    refused GermSectionOpenConic { a_face: FaceKey(3v1), a_kind: Cone,
    b_face: FaceKey(6v1), b_kind: Plane, conic: Hyperbola }

The box face stands a rounding gap (≈ 7e-17) off the frustum's virtual apex, a discriminant `D = sin(1e-6)` from tangent, so the far branch of its hyperbola starts ≈ 7e-11 from the apex: past the band at 1e-12. The frustum stays ≈ 0.55 clear of the apex, and over its span the generator line pair stands within ε of the section (the row's `pair_miss` oracle).

- Main read the pair at the cone face's reach (`pk_section`, deleted by PR 9603), where the apex lane's line pair stands in for the section, and built.
- PR 9603 reads the pose once over the operation's region (`pair_section/plane_cone.rs`, `plane_cone_section_read` at `Reach::Ball(region)`), which holds the apex. There it reads a hyperbola (`PlaneConeSection::OpenConic`), which has no carrier, so the pair is held off the value (`topo` `join::held_off_the_value`) and the frame read refuses `GermSectionOpenConic` through the held pose.
- Likely mechanism, not yet traced: the apex lane's stand-off test (`intersect.rs` `plane_cone_section_read`, `pn_apex_pair_reach` on `pair_bound`) reads the branch's start against `reach`; over the region the start lies inside, and over the face's reach it does not.

A body becomes a typed refusal on this pose at 1e-12. That is PR 9603's, not main's.

## Done when

The pose builds again at 1e-12, or the orchestrator rules the refusal a limit and the row's pin says so with its reason. Two directions, neither tried:
1. Read the plane × cone pose at the cone face's reach intersected with the region (as `route_pose` and the offset door already read the pair at their edge's reach), so the value lists the cut generators of a line pair whose apex the reach does not hold (a pose the value carries).
2. Keep the region reading, and where it is an open conic, let the plane wall lane read the pair at the face's reach (`chord_join::section_case` already does) and carry the line pair there.
Either changes which reach the section value reads for this pair, a C5 question for the orchestrator.

## 2026-12-20: closed by PR 9603's fix pass (direction 2)

PR 9603's single FULL review (finding 1, MAJOR) measured the class as wider than this row: the region holds a cone's virtual apex, the plane stands within ε of it, and the far branch starts past ε. The box face turned `0.1` rad past tangent and moved `±ε/2` refused every op at both apex heights at the default ε, 1e-6 and 1e-12 (`GermSectionUnbuilt { Refused(ApexStandOff) }`, `pn_apex_pair_reach`), and this row's own pose refused all six ops at both heights at 1e-12, where main builds every one (review probe run 50682387163).

The orchestrator took direction 2 in the PR: a germ inside both faces of a pair the table holds off the value is read at the cone face's reach (`topo` `join::line_pair_at_the_face`), where the line pair is a straight locus, and a straight partner must lie on the germ's own line (`join::partners`, as two cones through one apex). The class is pinned by `a_box_face_through_a_virtual_apex_builds_every_op` and the new `a_box_face_moved_within_eps_of_a_virtual_apex_builds_every_op`, both apex heights, every op in both orders, green at the default ε, 1e-6 and 1e-12 (the PR's body has the runs). Direction 1, the value itself read at the face's reach, is `the-plane-cone-value-reads-a-virtual-apex-pair-over-the-region-not-the-face` (P1).
