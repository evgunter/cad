---
id: doors-that-read-the-plane-cone-section-do-not-carry-its-open-conic
kind: issue
title: the Boolean germ, the split chord and the per-chart and general offset doors refuse the plane×cone parabola or hyperbola the axial door now rests
status: dispatched
opened: 2026-10-28
priority: P1
cost: H
branch: shell/open-conic
---


Found by `a-classified-pairs-section-states-the-bounds-that-retire-the-tube`.
The axial door now mints a moved cone/cap hyperbola between its corners and
the arc rests, its tube retired by the plane×cone section's stated bounds
(`geom_brep::intersect::tube_bounds`, C2). Every other door that reads
`geom_brep::plane_cone_section` still refuses the open conic, typed:

- the Boolean's germ frame, `crates/topo/src/boolean/join.rs`
  (`pk_germ_frame`, `FrameError::OpenConic` →
  `BooleanError::GermSectionOpenConic`): it has no crossing layer for a
  NURBS carrier, which is still the reason;
- the split's chord, `crates/topo/src/chord_join.rs`
  (`SplitJoinError::OpenConicChord`);
- the general offset door, `crates/topo/src/offset_derive.rs`
  (`SectionVerdict::OpenConic`, at its plane×cone arm);
- the per-chart door, `crates/topo/src/replace_face.rs` (its plane×cone
  edge check, `SectionVerdict::OpenConic`).

The split's and the offset doors' reasons said the arc "cannot yet be
certified on a cone"; that is no longer the reason, and the texts now say
the door does not carry it. Each door minting the arc (the window from its
own corners, `ConicBranch::arc`) would let it rest wherever the section
states the bounds, as the axial door does. Ev's reservation on the
exemption ("i'm still not totally sure about having special cases for the
parabola and hyperbola", PR 5652) bears on how far to spread it.

- 2026-11-02 — moved from OFFSET to SHELL by `git mv` when OFFSET merged into SHELL, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and OFFSET had fallen far under it).

- 2026-12-18 (`sectcone/plane-cone-on-the-value`): the Boolean holds
  plane × cone on the section value, which lists the parabola or
  hyperbola as open components with no carrier (`NoCarrier::Parabola` /
  `Hyperbola`). Its germs ride no carried component: they name none and
  take the plane wall lane as before (`join.rs` `open_conic_pose`), and
  the join's frame read of the pair refuses `GermSectionOpenConic`
  through the carry's `Unminted` refusal (`face_pair_section_loops`,
  `section_unbuilt`; row
  `plane_cone_carried_rows::a_pose_that_carries_nothing_refuses_typed`).
  `pk_germ_frame` and `FrameError::OpenConic` are gone. Carrying it is
  minting the component's carrier on the value (a NURBS
  `ClassCarrier::Span`) and letting the open conic ride the carried lane.

- 2026-12-25 — **Who meets it**, from PR 11084's review: a plate chamfered
  round a corner of a round rim, then cut by a box whose side passes through
  that corner. The side is parallel to the bevel's axis, so it cuts the
  frustum in a hyperbola, and the cut refuses `GermSectionOpenConic`.

- 2026-12-23 — P1, from P2: a design page marks this as *Not yet*, and
  an ordinary cut, a plane parallel to a cone's axis, refuses in the
  Boolean, the split and two offset doors.
