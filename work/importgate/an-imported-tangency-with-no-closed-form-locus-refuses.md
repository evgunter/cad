---
id: an-imported-tangency-with-no-closed-form-locus-refuses
kind: issue
title: An imported tangent edge whose pair has no closed-form tangent locus (a spline wall, an off-axis pose) refuses not-yet-supported
status: open
opened: 2026-11-18
priority: P3
cost: H
---



Found by `importgate/build` (PR 7128).

## What

An imported tangent edge's carrier is built as one of the closed-form
curves that its two walls share, which `geom_brep::curve_kinds` lists for
each pair of kinds. Two parallel cylinders of which one is elliptic are read
where they touch along one line. Where they touch along two, as the two
halves of an egg do (a half circle and a half ellipse on one axis), the edge
refuses as a tangency along a line that may not be the only one: the section lists both
lines (`CcStance::Abreast`), and `elliptic_walls_locus`
(`crates/geom-brep/src/locus.rs`) answers for one alone. An egg's edge that
is a ruling of both halves to within the run's ε does import, as the row
that the two share. A tangency of
any other pose or pair, and a tangency
against a spline wall (which the file band reads from the section's
`Tangent` verdict), has no construction, and refuses
`StepImportError::NotYetSupported` naming this row (`TANGENT_LANE` in
`crates/step-import/src/build.rs`). No file of the committed corpus
reaches it at PR 7128's head.

## What would close it

C7 tangent-locus constructions for the poses a file states: the
off-axis quadric pairs, and spline × implicit and spline × spline
contact curves.

## Third-party files (2026-12-23)

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused. Three reach this refusal:

- `isl-org/OpenBot` @ `75e7f8323c3b`, `body/diy/cad/glue_body/glue_connector_bottom.step` ($; MIT; sha256 `16efd02c5705`).
  **Imports now** (the ruling a cone shares, branch
  `importgate/polygon-bends`): its flat walls are tangent to a cone along
  a ruling.
- `luxonis/depthai-hardware` @ `0df22b26389f`, `adapters/T-Slot-profile/VESA_ADAPTER_top.STEP` (SolidWorks 2021; MIT; sha256 `c581edf0ca4b`)
- `KiCad/kicad-packages3D` @ `b8b3cfdfad88`, `Resistor_THT.3dshapes/R_Axial_Power_L25.0mm_W6.4mm_P27.94mm.step` (kicad StepUp; CC-BY-SA-4.0 + KiCad exception; sha256 `b58209439b11`)

A fourth is `low_cost_robot/gripper_trigger.step` (committed in the wild
corpus), at its edge `#393`, a cylinder and a torus: that one is built since
two tubes' section circle is, and the file refuses further on
(`an-edge-shorter-than-the-files-band-is-built-at-one-point-and-refuses-as-running-backward`).
A fifth, read at
ε_in 1e-7 (its own 1e-8 refuses earlier, on a gap in the file), is
`open-dynamic-robot-initiative/open_robot_actuator_hardware` @
`66af1522b4fb`,
`mechanics/foot_contact_switch_v1/step_files/foot_structure.STEP`
(sha256 `0a8abaa62780`), at `#301`, two tori.

The first of them, a plane tangent to a cone along a ruling, is read as
the row it is of both walls where the ruling stays clear of the cone's
apex, and refuses here at edge `#95`, whose ruling ends at the apex: a
row is certified only clear of a chart's singular points.

## Two poses our own exports reach (2026-12-23, PR 10224)

Each has its own row: a swept pipe's bend
(`a-swept-pipes-bend-refuses-to-re-import-where-it-leaves-tangent`, closed
by the section circle of two tubes), and a
revolved blend beside a cone or another blend
(`a-revolved-blend-beside-a-cone-or-another-blend-refuses-to-re-import`).

## Two more poses (2026-12-24, branch `importgate/pipe-bends`)

- **A bend ended by a ball of its own radius**: sphere × torus, the ball's
  centre on the circle of the torus's tube centres. A hand-written file
  refuses here. The two are tangent along the tube's own section circle,
  so it is the closed form of two tubes' section circle with a
  point for the second spine. **Served**, and a body of ours states it: a
  section with an arc centred on the bend's axis sweeps a ball there,
  tangent to the torus the arc sweeps in the next leg. (A ball that is
  wider crosses the bend, and imports.) The union of such a bend and
  ball refuses `TangencyUnsupported`. The same ball on a straight
  re-imports, as a coaxial pair.
- **A bent bar of polygon section**
  (`a-swept-polygon-sections-bend-refuses-to-re-import`), closed by
  the ruling a cone shares with its partner.

## A filleted round corner, off its own cut (2026-12-26, branch `export/spiric-fourth-order`)

A plate whose outline is a chord and an arc of radius 1, its top rim
filleted at 0.1 round both corners, then cut by a plane square to it 0.02
off a corner. It exports, and re-import refuses here: "a tangency of its
cylinder and its torus along no circle of theirs". All 18 poses tried at
ε = 1e-9 did (arcs of 240°, 180° and 120°, the plane turned −20°, 20° and
50°, on either side of the corner). Which edge of the file it names was not
looked at. `sweep`'s `spiric_rim::a_filleted_plate_cut_beside_its_corner_exports`
builds one.
