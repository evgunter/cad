---
id: readers-whose-only-row-was-a-cylinder-of-radius-in-the-band
kind: issue
title: Seven reader arms had their only row on a cylinder whose radius lay in the band, a fixture the radius witness no longer admits
status: open
opened: 2026-12-01
priority: P3
cost: M
---


Filed by GERM's S3a lane (`germ/sizes-s3a`, PR 7998's fix pass).

## Measured

S3a gives `Surface::Cylinder` and `Surface::Sphere` a radius witness
(`geom::Radius`): no cylinder or sphere exists whose radius is not
decided positive on the run's band. Seven rows stood on a cylinder of
radius under or inside the band and were deleted with that fixture.
Each row's contract was a reader's own, not the radius's, so each
reader arm below is left with no row. Two were tried on a witness
cylinder with the sub-band size moved to the carrier
(`a_meridian_centred_on_the_axis_reads_azimuth_zero`,
`a_sub_band_rim_reads_its_radial_circle_at_its_sup`): the incidence
reading refuses a rim that is not at the cylinder's radius
(`IncidenceRefusal`, "the carrier's points are not at the cylinder's
radius from its axis") before the class is read, so the arm is not
reached that way either.

| deleted row (on main) | reader arm, now without a row |
|---|---|
| `geom-brep` `certify.rs` `an_in_band_arm_quoting_a_zero_wedge_stays_undecided` | `EdgeCurve::certify`'s transversality arm where the arm gate's escalation quotes a wedge decided zero (`dihedral_arm_wedge`, `crates/geom-brep/src/dihedral.rs:1110`): it must stay the arm's undecided escalation and never read as `CertifyError::ArmCollapsed`. The arm there was the cylinder's in-band radius. |
| `topo` `link/chord_rows.rs` `a_tight_cylinder_face_on_a_plate_reads_by_its_sector` | the link's pairing of a face whose carriers' cosine over the folded arm (`geom_brep::folded_lever_arm`, `crates/geom-brep/src/dihedral.rs:1164`) is in band, read by its sector instead. The folded arm was the cylinder's radius at the band's geometric middle. |
| `topo` `pcurves/turn_miss.rs` `a_sub_band_turn_decides_the_lift_its_gap_meets` (the file went with it) | the near-pole read of a closed carrier's turn (`lever_periods`, `crates/topo/src/pcurves/decision.rs:2049`) at a lever under `escalate/π`, where the marks read Zero or in band and the read takes the orbit point the gap meets. The row shrank a wall's radius under its stored rows (`*radius = r`), which the witness's private field forbids. |
| `geom-brep` `pcurve_cache/radial_pair_rows.rs` `a_meridian_centred_on_the_axis_reads_azimuth_zero` | `derive_harmonic`'s meridian for a rim whose radial circle reads Zero (`Derivation::CylinderMeridian`, `crates/geom-brep/src/pcurve_cache.rs:11805`): the azimuth read off the chart's `u_ref`, at `f64` and `Interval` alike (PR 5225's delta review, G1). |
| `geom-brep` `pcurve_cache/radial_pair_rows.rs` `a_sub_band_rim_reads_its_radial_circle_at_its_sup` | the class reading's in-band arm (`pcurve_chart_radial_moving`, `crates/geom-brep/src/pcurve_cache.rs:11730`) for a rim on a cylinder: `ChartClass` "not yet". |
| `geom-brep` `pcurve_cache/cylinder_line_rows.rs` `a_ruling_in_band_on_a_band_scale_cylinder_ends_not_yet` | the projected lane's sector reaching the axis on a cylinder of radius under the escalation edge (`LaneGap::Pose`, `crates/geom-brep/src/pcurve_cache.rs:2684`), ending "not yet" and never as a kernel defect. |
| `geom-brep` `tests/periodic_chart_closure.rs` `a_cylinder_under_k_eps_with_admitted_rims_measures` | `props`' axis class (`props_circle_axis_class`, `crates/geom-brep/src/props/curved.rs:309`) admitting a rim by the rim's radius where the surface's is under `Kε`; its two refusals (a rim in the class's band, a rim within ε of the axis) went with the row. |

## What a fix has to supply

For each arm, one of two things, decided by whether anything but a
cylinder or a sphere of sub-band radius reaches it:

- a row on a fixture that still reaches it (a cone near its apex, a
  torus tube until its own witness lands, a spline patch of tight
  curvature), where there is one; or
- the arm's retirement, where the witness has made it dead code, with
  its K name leaving the roster in the same change.

`[sizes]`' S7 re-greps the readers of a stored radius; these are
readers of a size derived from one (an arm, a lever, a class
amplitude), which that grep does not find, so they are listed here.
