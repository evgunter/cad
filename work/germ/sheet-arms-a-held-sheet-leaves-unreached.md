---
id: sheet-arms-a-held-sheet-leaves-unreached
kind: issue
title: Readers' arms that a held spindle sheet leaves unreached by any surface a face holds
status: open
opened: 2026-12-02
priority: P3
cost: E
---


Filed by GERM's S3c lane (`germ/sizes-s3c`).

## Measured

S3c makes `Surface::Spindle` hold a `geom::SpindleSheet`, its tube and its
range `−r < R ≤ r`, `R ≠ 0` decided on the run's band where the sheet comes
to exist. S3b had moved the rows that needed a degenerate revolved circle
onto `Surface::Spindle`, which then held raw datums. Two arms were reached
only through such datums, and no surface a face holds now reaches them:

- **`props_meridian_radial`** (`crates/geom-brep/src/props/curved.rs`,
  `torus_meridian_orient`'s `RigidMotion::from_aim_and_reference`). A
  meridian edge that passes `props_meridian_fit` is centred `|R|` from its
  surface's axis, and `|R|` is past the band on both kinds (a ring's
  `R > r`, a sheet's `R ≠ 0`). The rows that reached the radial's zero
  (`Defect`) and its in-band escalation built a sheet at `R = 0` and
  `R = 3·zero`, a sphere and no sheet. They are deleted
  (`geom-brep/tests/torus_meridian_radial.rs`). With `R` just past the
  escalation band (`1.01·escalate` to `10·escalate`), the radial reads and
  the loop goes on to refuse as `ChartLoopOpen`, so the arm is unreached.
  Whether it becomes a kernel invariant or stays a typed defect is
  this item.
- **`SingularMiss::CuspUnsided`** (`crates/topo/src/pcurves/decision.rs`,
  `apex_side`). An end at a sheet's apex reads `±v*` at the polar radius
  `r`, a margin of `r·v*`. With the far end `R + r` past the band,
  `r·v* ≈ √(2r(R + r))`, which is past the band too, so an end at the
  apex decides a side. Its row (`topo` `pcurves::sheet_apex_rows`'
  `a_sheet_apex_end_that_reads_no_side_refuses`) read a lemon of zero
  height (`R = −r`). It now plants its ends at `v = 0` beside a real
  lemon's apex, so the arm keeps a row, but no pcurve of a held sheet
  reaches it.

## Not measured

Whether either arm can be reached at an `Interval` end whose `v`
enclosure is wide enough to straddle zero. No row builds one.
