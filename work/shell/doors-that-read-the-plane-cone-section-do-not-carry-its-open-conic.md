---
id: doors-that-read-the-plane-cone-section-do-not-carry-its-open-conic
kind: issue
title: the Boolean germ, the split chord and the per-chart and general offset doors refuse the plane×cone parabola or hyperbola the axial door now rests
status: closed
opened: 2026-10-28
closed: 2026-12-29
priority: P1
cost: H
branch: shell/open-conic-offset
pr: 12078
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
    at most 5/4 and turning through at most a right angle
    (`conic_arc.rs`, "The arc").
  - **A long arc's speed ranges over many orders, and it passes the apex
    as close as it likes**, so a reader that bounds it whole, or in even
    pieces, refuses or runs out of pieces. Five read it by its own spans
    or halve a piece that is too long for what it stands beside: the
    point walk and the curvature bound
    (`geom::carrier_speed::speed_inf_between`, `curvature_hi_over`), the
    curve pairs' meeting walk, the section's bounds
    (`section_bounds.rs`) and a cone net's envelope
    (`pcurve_cache/projected.rs`, `axis_cuts`). The mesher does not yet
    (`a-spline-edge-is-chorded-at-its-fastest-spans-step`). A cone a
    metre high cut ten micrometres off its axis builds at ε 1e-9.
  - **A section decided a parabola still has its own `K`.** Minted with
    `K` zero it stood off the true curve by more than the band a metre
    down, and sites on it were on no component. It is minted as the
    conic it is.
  - **A second bite through one cone wall refused `RingHomingAmbiguous`.**
    The first bite's run borders the piece it leaves on every side, so no
    path had an end off the run. A ring no path places is now read by its
    vertices through the point-in-face door
    (`chord_join::ring_in_run`), on every curved wall.
  - A split beside such an edge is
    `split-beside-a-nurbs-edge-refuses-run-edge-carrier`.
  - What it still refuses, each with a row:
    `a-cut-within-a-thousand-epsilon-of-a-cones-axis-runs-the-meeting-walk-out`,
    `a-section-turning-micrometres-from-an-apex-owes-a-tube-that-cannot-pass`,
    `a-box-edge-that-touches-a-cone-at-its-sections-vertex-refuses-the-pierce`,
    `a-plane-a-hair-steeper-than-a-cones-generator-escalates-its-section`,
    `a-hyperbolas-arc-is-not-minted-at-an-enclosure-scalar`,
    `a-site-between-a-hyperbolas-two-branches-ends-as-a-kernel-defect`.

- 2026-12-24 (`shell/open-conic-split`): the split carries it. A cone
  face's crossings are walked by their height along the branch, and each
  chord is the arc between two of them (`splitting/join.rs`
  `open_conic_pairs`). The readers past the chord, a half's edges and a
  section's turn, read it as any spline.
- 2026-12-26 (`shell/open-conic-offset`): the per-chart and the general
  offset doors carry it. The moved edge continues on the component of the
  section value that `offset_derive::section_components` picks for a
  marched section too, and once its corners are known the arc is minted
  again between them (`replace_face::pair_over_its_span`). The axial door
  takes a cone's corner between two planes along the axis, and beside one,
  so a chamfered nut shells. Closed: every door of this row mints the arc.
  What each still refuses has a row:
  `a-corner-at-a-cones-apex-ties-between-the-nappes`,
  `an-arc-that-comes-slantwise-to-a-shared-corner-reads-as-undecided`,
  `reanchor-does-not-extend-a-spline-carrier-the-wall-would-carry`,
  `a-shallow-cones-cut-refuses-branches-part-when-its-apex-drops-past-the-edge`,
  `a-steep-cones-cut-refuses-off-its-region-on-a-small-outward-move`,
  `a-bitten-shallow-cone-refuses-its-offset-only-after-step`.
