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

- 2026-12-23 — P1, from P2: a design page marks this as *Not yet*, and
  an ordinary cut, a plane parallel to a cone's axis, refuses in the
  Boolean, the split and two offset doors.

- 2026-12-23 (`shell/open-conic`): the Boolean carries it. What was
  learned:
  - **It needed no crossing layer.** Once the value lists each branch
    with its arc over the region (`pair_section/plane_cone.rs`,
    `ConicBranch::arc_over`), the carried lane chords it as it does any
    spline component. The earlier reading here, that the Boolean lacked
    one for a NURBS carrier, was wrong.
  - **An arc of several quadratic spans rested on no edge.** Two spans
    met at a double knot, and tier 3 reads an edge's `C¹` off its knots
    (`[topology]`, `CreasedCurve`). The branch is one homogeneous
    quadratic, so simple knots put into it leave it the same curve: the
    arc is one spline on simple knots at any length, each span weighing
    at most 5/4 (`conic_arc.rs`, "The arc").
  - **A long arc's speed ranges over many orders**, so a reader that
    bounds it by the whole carrier's least or greatest speed refuses or
    runs out of pieces. The point walk and the curvature bound read the
    knot spans they meet (`geom::carrier_speed::window_speed`). A cone a
    metre high cut a micrometre off its axis builds.
  - **A second bite through one cone wall refused `RingHomingAmbiguous`.**
    The first bite's run borders the piece it leaves on every side, so no
    path had an end off the run. A ring no path places is now read by its
    vertices through the point-in-face door
    (`chord_join::ring_in_run`), on every curved wall.
  - A split beside such an edge is
    `split-beside-a-nurbs-edge-refuses-run-edge-carrier`.

- 2026-12-24 (`shell/open-conic-split`): the split carries it. A cone
  face's crossings are walked by their height along the branch, and each
  chord is the arc between two of them (`splitting/join.rs`
  `open_conic_pairs`). Two readers past the chord had no spline arm: an
  edge with both ends on the plane is now held by its control points
  (`splitting/finish.rs` `edge_held`), and a section polygon with such an
  edge by the area it encloses (`certify_enclosed_area`).
- 2026-12-24 (`shell/open-conic-offset`): the per-chart and the general
  offset doors carry it, through `offset_derive::section_closed`. The arc
  runs over the ball the moved edge can occupy, on the branch the old
  edge's middle stands beside. Two refusals stand behind it, neither of
  them the arc's: `a-corner-at-a-cones-apex-ties-between-the-nappes` and
  `a-chamfered-hex-nut-refuses-to-shell-at-the-axial-doors-corner`.
