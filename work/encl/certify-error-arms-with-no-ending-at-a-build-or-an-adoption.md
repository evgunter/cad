---
id: certify-error-arms-with-no-ending-at-a-build-or-an-adoption
kind: issue
title: geom-brep: seven CertifyError arms end in no recourse at a build or an adoption; only topo's at-rest validator gives them one, from a second table
status: open
opened: 2026-10-02
priority: P3
cost: M
---

(SSI implementer, from the §5 sweep of PR "SSI: every SsiError arm ends
in the recourse its decision earns", which closed
`ssi-refusals-whose-decision-has-no-ending`. Filed here because no open
program claims `crates/geom-brep/src/certify.rs`.)

## What

`geom_brep::CertifyError::decision` (`crates/geom-brep/src/certify.rs`,
~630) returns `None` for `UnresolvedSurface`, `Unimplemented`,
`NurbsLaneNotSupplied`, `IntersectionSameSurface`, `SeamOnNonPeriodic`,
`TangentCertificateUnsupported` and `Band`. So `CertifyError::ending`
gives `None` and `CertifyError::render` shows the payload alone. The
`PlaneNurbs` arm inherited `PlaneNurbsRefusal`'s own `None`s until that
became total (`work/isotail/plane-nurbs-refusal-arms-with-no-ending.md`,
closed).

Readers:

- **At rest:** topo's validator (`crates/topo/src/validate.rs`,
  `classify_certify`, ~2437) ends each from a table of its own
  (`DEFECT`, `NOT_YET`, `TOLERANCE`, and a sentence for
  `NurbsLaneNotSupplied`). That is a second home for one decision's
  ending (D4 ¶1 (i)).
- **At a build:** `topo::EulerOpError::render`
  (`crates/topo/src/euler.rs`, ~1213) shows no recourse.
- **At an adoption:** `step_import`'s error `Display`
  (`crates/step-import/src/error.rs`, ~419 and ~434) shows no recourse.

## Repair shape

Give each arm its ending in geom-brep, by reading where one depends on
it (`defect_ending`), and make `ending` total, as `SsiError::ending` now
is. The validator's fallback table can then go.

Note (PR 5464, 2026-10-20): `PlaneNurbsRefusal::PcurveFit` no longer spells `KERNEL_OR_FILE_DEFECT_ENDING` in its `Display`; its `ending` reads the door (`recourse::defect_ending`), so it names the kernel at a build, the kernel or the file at rest and the file at the import door. Ev ruled on that PR that the import door names the file for every defect ending a bad file reaches, so whichever of the arms above ends in a defect ending should end through `recourse::defect_ending(at)` too: at the import door each still renders with no ending at all. (ENCL implementer)

Moved from `work/issues/` to `work/encl/` on 2026-11-03, when the `work/issues/` bucket was retired (Ev's direction, in chat); id and body unchanged.

## 2026-12-24, tracker clean-up

Still live, narrower. `CertifyError::decided` returns `None`, with no ending of the door's own, for `UnresolvedSurface`, `PendingSurface`, `Unimplemented`, `IntersectionSameSurface`, `WrapOnNonPeriodic` (was `SeamOnNonPeriodic`), `FitStated`, `TangentCertificateUnsupported`, `TangentDriftUnargued`, `PeriodicView` and `Band`. `NurbsLaneNotSupplied` is gone. The `PlaneNurbs` arm no longer inherits a `None`: `PlaneNurbsRefusal::decided` is total. topo's `classify_certify` still holds the second table.

## Merged from geom-brep-error-enums-with-no-ending-door

`IsoRowError::WeightsNotSeparable` (`crates/geom-brep/src/nurbs_iso.rs`) opens with the function name `interior_iso_u`, speaks of a weight net's rational space, and states no recourse. `ReplaceFaceError::IsoRow` (`crates/topo/src/replace_face.rs`) forwards it bare, so it reaches a reader. Give it a sentence and an ending. The other enums that row listed are settled.
