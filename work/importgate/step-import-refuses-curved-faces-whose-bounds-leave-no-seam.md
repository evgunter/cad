---
id: step-import-refuses-curved-faces-whose-bounds-leave-no-seam
kind: issue
title: step-import: a curved face refuses where no straight seam clears its rings, on a tube band, and on a spline wall
status: open
opened: 2026-12-23
priority: P3
cost: M
---


Left by `importgate/curved-rings`, which reads a curved face with several
bounds (`crates/step-import/src/entities.rs`, `curved_bounds`). Each of these
is a face a sound file may state, and each refuses typed. No file of the
2026-12-23 sweep states one.

- **A seamless band, or a cap, whose rings together cover every azimuth.**
  The seam the import adds is a straight ruling or meridian
  (`normalize.rs`, `band_seam_azimuth`; `normalize/singularity.rs`,
  `spoke_azimuth`), and none is clear. A seam running round the rings, or
  through one, would do. Each ring edge's azimuths are bounded by balls that
  hold it (`chart::swept`), so a gap narrower than those balls are wide, a
  few hundredths of a radian, refuses here too.
- **A band or a cap with a ring that runs to the surface's axis**, whose
  azimuths no ball bounds (a ring through a sphere's pole).
- **A sphere's rim beside a ring through its pole**, whose winding is not
  read.
- **A torus band between two circles of the tube**, stated without its seam.
  The re-mint reads rims about the torus's axis only.
- **A face with more than one bound on a spline surface** that recognition
  makes no analytic kind: which bound is outer is not read on a spline's
  chart.
