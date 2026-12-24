---
id: a-blend-whose-closed-form-is-coaxial-and-unbuilt-refuses
kind: issue
title: A blend that has an exact band is refused where its arm is not written: a fillet between a torus and a coaxial support, and a chamfer of any coaxial pair but cylinder and plane
status: closed
opened: 2026-12-24
priority: P1
cost: M
closed: 2026-12-24
pr: 10369
branch: canal/coaxial-arms
---


Found while the band with no closed form was designed (PR 10289).

- A torus and a plane, or any other coaxial support, meet in a circle. The
  ball's centre runs along a circle, so the band is a torus. The torus's
  meridian is a circle in the half-plane where the arm is drawn, as the
  sphere's is. It refuses `SpineUnsupported`
  (`crates/sweep/src/blend/battery.rs`, `ARM_ROSTER`).
- A chamfer of any coaxial pair is the cone through its two foot circles.
  Only cylinder and plane is written (`CHAMFER_SUPPORTS`).

Where a closed form is shown, the band is that form and never a fit
(`[verdicts.consumers]`, `[surfaces]`). So these keep refusing when the
fitted band lands, while a pair tilted slightly off its axis builds.

The arm should be chosen by the shape of the ball's path and not of the
edge. A plane through a torus's axis cuts a circle too, but there the
offsets meet in a spiric, and the band has no closed form.

## Done when

Both build, and they land no later than the fitted fillet, so that no
finished state refuses the exact pose and serves the tilted one.
