---
id: step-import-refuses-a-ring-the-kernel-measures
kind: issue
title: step import refuses every ring on a curved face, though the kernel measures one on a cone wall and on a rim-and-ruling cylinder or torus wall
status: closed
opened: 2026-10-10
priority: P0
cost: M
closed: 2026-12-23
pr: 10265
branch: importgate/curved-rings
---

Filed by GERM's PR 4484 fix pass, which corrected the prose that gave
the old reason.

`step-import`'s face gate (`entities.rs`, the multi-bound curved-face
arm of the face reader, after `is_periodic_band`) refuses every curved
`ADVANCED_FACE` with more than one bound that is not a seamless
periodic band, as `StepImportError::Topology`. Its stated reason was
that the kernel has no volume construction for a curved face with
rings. That is no longer so: `topo::props::face_flux` reads a ring on
a cone wall, and on a cylinder or torus wall whose edges are lines and
circles (`geom_brep::props::curved_face_loops`), and refuses only the
rest (`MassPropsError::RingOnCurvedFace`).

So a file carrying, say, a cone wall with a box's footprint as a hole
(a ring of ellipse arcs) refuses at import, although the kernel holds
and measures the same body built through its own union
(`sweep`'s `reach_cone_root_lane` rows). What the
importer needs before adopting such a face is its own business, and
not settled here: the outer bound's inference on a curved chart
(`chart::infer_outer`, already reached for a band's tie), and tier 3
at rest on the adopted body, which refuses what props cannot read.


- 2026-11-02 — moved from FOREIGN to IMPORTGATE by `git mv` when FOREIGN merged into IMPORTGATE, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and FOREIGN had fallen far under it).

## Third-party files (2026-12-23)

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused. Eight refuse here,
more than for any other cause, from Onshape, SolidWorks, ACIS and KiCad. A
cross-hole or a boss on a cylinder is enough, so it is P0,
with `step-import-refuses-a-ringed-cylinder-wall-the-kernel-measures`. Not
measured: whether each file's ring is one the kernel can already measure.

- `pollen-robotics/AmazingHand` @ `3e8241074df3`, `cad/step/Amazing Hand Parts - Link.step` (ONSHAPE BY PTC INC, 1.200; CC-BY-4.0; sha256 `682d87c9be4d`)
- `open-dynamic-robot-initiative/open_robot_actuator_hardware` @ `66af1522b4fb`, `mechanics/actuator_module_v1/step_files/motor_antigravity_4004_custom_shaft.STEP` (SolidWorks 2017; BSD-3-Clause; sha256 `aed48801c939`)
- `open-dynamic-robot-initiative/open_robot_actuator_hardware` @ `66af1522b4fb`, `mechanics/actuator_module_v1/step_files/transmission_pulley_at3_t10_motor.STEP` (SolidWorks 2017; BSD-3-Clause; sha256 `da8c5bccfcbc`)
- `open-dynamic-robot-initiative/open_robot_actuator_hardware` @ `66af1522b4fb`, `mechanics/foot_contact_switch_v1/step_files/foot_structure.STEP` (SolidWorks 2017; BSD-3-Clause; sha256 `0a8abaa62780`)
- `KiCad/kicad-packages3D` @ `b8b3cfdfad88`, `Varistor.3dshapes/RV_Disc_D9mm_W4.2mm_P5mm.step` (kicad StepUp; CC-BY-SA-4.0 + KiCad exception; sha256 `bb9bf9f38149`)
- `usnistgov/engineering-design-models` @ `dc4ed1c352bf`, `models/STEP/STI/piston/piston.stp` (ST-ACIS; US-Gov PD as asserted by NIST; sha256 `53e51989a305`)
- `usnistgov/engineering-design-models` @ `dc4ed1c352bf`, `models/STEP/STI/clevis21/clevis21.stp` (ST-ACIS; US-Gov PD as asserted by NIST; sha256 `4fff420338c4`)
- `usnistgov/engineering-design-models` @ `dc4ed1c352bf`, `models/STEP/STI/mohne/mohne.stp` (ST-ACIS; US-Gov PD as asserted by NIST; sha256 `6055a001a96b`)

## Closed

A curved face with several bounds is read off how each bound winds its
surface's axis (`entities::curved_bounds`): bounds that wind nothing nest,
two that wind oppositely are a seamless band's rims, one alone on a cone or
a sphere is a cap's rim, and any of the three may hold rings. A spline face
with more than one bound still refuses, and so do bounds that name no one
region. `crates/step-import/tests/a_ringed_curved_face_reads_back.rs` reads
back ringed cylinder, cone, sphere and torus walls the kernel built, each
stated several ways, and a ball's zone without its seam, plain, bored and
pocketed.

The eight files, against Open CASCADE (`BRepGProp::VolumePropertiesGK`,
cadquery-ocp 8.0.1.1):

| file | now | import, mm³ | Open CASCADE, mm³ |
|---|---|---|---|
| Amazing Hand Link | imports | 1559.3701954382 | 1559.3701954382 |
| transmission pulley | imports | 226.9848232942 | 226.9848232942 |
| varistor | imports | 223.2692892832 (± 6e-7) | 223.2692892671 |
| custom shaft | imports at an ε_in of 2e-7 m, and is refused at the 1e-8 m it declares: its holes' edges are printed up to 1.6e-7 m off their surfaces (PR 10536; when this table was written an edge was read at three points, and it imported at its own) | 413.3991773 (± 1.4e-6) | 413.3991345330 |
| foot structure | refuses at `#114`, whose printed curve stands 8.2e-8 m off its surfaces' section where the file declares 1e-8 m; at ε_in 1e-7 it refuses at `#301`, `an-imported-tangency-with-no-closed-form-locus-refuses` | | 3172.3246262972 |
| clevis21 | refuses at the at-rest census: `the-census-cannot-pose-two-tiny-rims-of-an-imported-cone-band` | | 1712743.5687404 |
| mohne | refuses at `#2191`: `a-seamless-band-with-a-rim-that-is-not-coaxial-refuses` | | 231879.2916232796 |
| piston | refuses at `#265`: `degenerate-toroidal-surface-imports-as-a-spindle-sheet` | | 113104.9016505486 |
