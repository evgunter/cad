---
id: the-torus-readers-of-a-conic-ask-the-polynomial
kind: unit
title: the torus family and the remaining certified-lane readers of a conic ask the polynomial along it
status: closed
closed: 2026-12-14
pr: 9167
opened: 2026-12-13
priority: P1
cost: H
branch: conic/poly-torus
parent: the-certified-lanes-harmonics-of-a-conic-are-formed-about-its-centre
---


Cut by the orchestrator (2026-12-13) from
`the-certified-lanes-harmonics-of-a-conic-are-formed-about-its-centre`
(PR 7523's decision: every reading of where a conic is, is read from its
position through the polynomial along it). `conic/polynomial` (PR 9150)
built the position and the polynomial and moved the sphere, wall and cone
family onto it: `ConicForm`, the half-angle ladder formed by the polynomial
on request (`ConicPoly::half_angle_about`), the subdivision on the
polynomial's point-local jets, and the zero lane via
`ConicPoly::split_second`. This unit is what that lane left pinned:

- the torus family: `implicit.rs` `conic_torus_harmonics` and
  `conic_torus_jet`, their consumers `curve_face/circle_torus.rs` and the
  ellipse/torus door (degree four, formed by the polynomial's products),
  `TrigPoly` and `LadderForm::Harmonics`;
- `implicit.rs` `circle_sphere_harmonic`; `carrier_net.rs` `harmonic`;
  `curve_face/spline_face.rs` `of`; `curve_face/conic_oracle/exact.rs`
  `truth`; geom `curves/on_carrier.rs` `clearance` and `distance_within`.

The exact list is re-taken from the `#[expect(clippy::disallowed_methods)]`s
naming the parent row on `conic/polynomial`. Mutant-pinned rows specific to
the centre form are rewritten against an oracle, never weakened. Owed and not
measured before: a torus in place of the sphere, at `f64` and `Interval`,
arc-held and centre-held, semi-axes up to the edge certificate's size limit.

Review tier: single, FULL (Fable 5.2). Certified-lane coefficients are
re-formed, and a wrong verdict there is silent.

## Closed (2026-12-14, PR 9167)

The torus family (`circle_torus`, `ellipse_torus` through `conic_torus_jet`),
the carrier net and the spline face read a conic through its position and
the polynomial along it. The reach door (`pose::within_reach`,
`STORED_FRAME_REACH`) refuses typed `PastReach` past the session box's reach. What remains:

- the reach is read against the session box until the rounding reach is
  handed down: `the-reach-doors-read-the-session-box-until-the-rounding-reach-is-handed-down` (P2);
- 12 band-edge answers lost at f64, each a sound refusal, unpinned:
  `the-torus-jets-centre-held-bound-carries-the-heights-flat-charge` (P2);
- `a-curve-face-reader-reads-a-surfaces-stored-axis-over-a-lever-with-no-reach-check` (P2).

