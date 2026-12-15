---
id: rederive-at-sym-and-probe-is-unchecked-on-cones-spheres-and-tori
kind: issue
title: rederive at Sym and Probe is checked on planes and cylinders only: cones, spheres and tori read by the structural walk are unrun there
status: open
opened: 2026-12-12
priority: P3
cost: E
---


Filed by `oneround/certified-role` (PR 9016). That unit made every role
read certify through the scalar's own `rederive` (`topo::props`),
`_structural` doors included. Before it, at `Sym` and `Probe` only the
certified doors ran `rederive`, and they read the same closed forms.

`role_battery_tests` holds structural against certified at `f64`,
`Interval`, `Sym<f64>` and `Probe` on planes (the polygon route and
face by face) and cylinders (`seamless_drum`). It does not cover a
cone, a sphere or a torus: topo's generic fixtures hold none at those
scalars but `cone_cap_in` (a cap, not a closed solid by itself).

The check: a closed cone, sphere and torus body at `Sym<f64>` and
`Probe`, each shell's volume role read with no lane and through
`QuadLane::certified()`, both orientations. A refusal from `rederive`
on a closed form the structural walk accepted would be a newly refusing
body at those scalars, though not one that ships: neither scalar
builds a part outside tests and the k-stats probe.
