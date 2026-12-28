---
id: step-import-refuses-curved-faces-whose-bounds-leave-no-seam
kind: issue
title: step-import: a curved face refuses where no straight seam clears its rings, on a tube band, and on a spline wall
status: open
opened: 2026-12-23
priority: P1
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
- **A torus bounded by rings alone**, its seams left out: the face goes round
  it both ways, and takes two seams that clear every ring
  (`OuternessRefusal::RoundTheTorus`).
- **A sphere bounded by rings alone, on some axes.** Any bound may be the
  outer one there, and the import takes the one that holds the rest in the
  chart, or else the one stated, or else the first. The wrap edges run to
  that one, so whether they clear the others follows the choice: of 20 tilted
  axes for a pocketed zone, 4 refuse with one bound stated outer and 1 with
  any other or none. Trying each bound in turn would leave no refusal to the
  choice.
- **A face with more than one bound on a spline surface** that recognition
  makes no analytic kind: which bound is outer is not read on a spline's
  chart.

## Three of our own bodies reach the last bullet (2026-12-26)

The STEP round-trip survey met a hole through one spline wall, which leaves a
ring in it, on three swept or lofted bodies at ε 1e-9. One refuses as the last
bullet says. Two refuse one step before, `RecognitionAmbiguous`: a face with
several bounds has to be promoted to a plane or a cylinder, and the cylinder
estimator is ill-conditioned on a wall that is nearly flat
(`exch/step-surface-promotion-in-band-ends-without-a-lever` is about that
refusal's form). Reading which bound is outer on a spline's own chart cures all
three. The kernel makes these, so the band is P1. Most holes in a spline wall
stop sooner, at the edge's own section
(`an-imported-edge-on-a-pair-the-c5-table-does-not-build-refuses`).
