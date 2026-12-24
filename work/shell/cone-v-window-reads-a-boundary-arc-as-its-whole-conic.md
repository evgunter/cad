---
id: cone-v-window-reads-a-boundary-arc-as-its-whole-conic
kind: issue
title: replace_face's cone v-window is wider than the face on a sub-arc rim, and misses an apex held inside the face
status: open
opened: 2026-10-25
priority: P3
cost: M
---


Found by the sweep of PRED's `D292` (the directional extremum of a
conic arc; PR body has the hit list).

`crates/topo/src/replace_face.rs`, `cone_v_range` (read by
`group_cone_v_window`): a `Circle` or `Ellipse` boundary carrier's
`v`-range is `centre ± amplitude` over the FULL period, whatever its
certified span `(t0, t1)`. `group_cone_v_window`'s doc says the hull of
the boundary's ranges "IS the face's window" and that "nothing is
padded"; for a face bounded by a sub-arc it is the window of the
arc's whole conic, so the window is wider than the face by up to the
arc's sagitta along the cone axis, and the comment beside the arm
("conservative on a sub-arc and exact on a closed rim") contradicts the
function doc.

The exact range now has a door: `v = (p − apex)·axis / cos α` is an
affine functional, so the arc's range is
`geom::curves::boxes::conic_arc_extent_along(carrier, t0, t1, apex, axis)`
divided by `cos α` (comparison-free, runs at the body's scalar). The
fix is that swap; what it changes is the replacement cone chart's
`v`-window on faces whose rims are sub-arcs, so it owes a look at what
reads `v_min`/`v_max` downstream (`replace_face.rs`, the cone arm of the
offset re-chart) and a row with a sub-arc rim.

- 2026-11-02 — moved from SHELF to SHELL by `git mv` when SHELF merged into SHELL, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and SHELF had fallen far under it).

## Merged from cone-v-window-misses-an-apex-held-inside-the-face

The same window falls short too. A cone face can hold its apex inside with
none of its boundary on it: a cap bounded by one circle, no seam, whose
loop winds once about the axis. The hull of the boundary's `v` ranges then
ends at the rim, and the offset's apex decision reads the wrong end.
No kernel door is known to build such a face (booleans were not
checked), but the construction API does: `clearance::cone_window`'s
`cone_cap` fixture.

`clearance::winds_nowhere` is the reading that tells the two apart (the
joint elements of the face's loops compose to the identity with no
reset). Take it here, widen the window to the apex where it fails, and
add a row that offsets the cap. The join's
`cone_window` (`crates/topo/src/boolean/join.rs`) now reads the face's own
cover (`cover::face_cover`), which may answer this window too.

`cone_v_range` also divides a height by `cos α`, which is
`a-cone-points-v-is-read-off-its-height-in-props-and-replace-face`'s
subject (PCERT); whoever takes one should read the other.
