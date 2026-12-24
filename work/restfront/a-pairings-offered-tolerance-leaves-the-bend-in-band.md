---
id: a-pairings-offered-tolerance-leaves-the-bend-in-band
kind: issue
title: A refused pairing offers a tolerance that decides it and leaves the edge's bend in band, so the edge refuses a second time
status: open
opened: 2026-12-23
priority: P3
cost: C
---


Where a smooth edge's material pairing refuses, `pairing_at_wedge`
(`crates/geom-brep/src/dihedral.rs`) checks that the tolerance the refusal
offers also reads the edge's wedge. It does not check the bend, which the
fold asks next.

Over an arm `a` that is the curvature's own radius, the pairing's margin is
`a·cos θ` and the bend's `½a`. At the default `K = 10` the pairing offers
`a·cos θ / 10`, where the bend's margin is five times the band's zero and
half its other end: in band. The edge refuses again, at the bend, with an
offer that does decide both.

`splitting::finish::smooth_arm_rows::a_refused_pairing_ends_as_the_pairing_decision`
shows it on its `K = 10` row. A pure tangency reads the same way, so it is
not the parting's doing.

**Fix:** quote the bend where its margin is in band at the pairing's offered
tolerance, as the wedge is quoted.
