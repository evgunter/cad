---
id: a-conic-walks-tangent-pose-reaches-to-the-rounding-reach-handed-down-from-a-tol
kind: unit
title: a conic walk's tangent pose reaches to the rounding reach, handed down from where a Tol is held
status: parked
opened: 2026-12-11
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
blocked_on: [a-conics-walk-against-a-torus-a-sphere-or-a-wall-reads-its-distance-from-the-surface]
refs: [9001]
---


Step 3 of the conic distance-walk's design (`[ev]` PR 9001), cut out of
that unit by the orchestrator's ruling of 2026-12-11: a crossing too
shallow to place is the tangent pose, decided first, its band reaching
to the run's rounding reach; with it the root slack
(`circle_torus_root_slack` and the quadric doors' slack) loses its
`Rounded` residual, the one charge the distance-walk unit leaves in
those doors.

**The ruling this row builds.** The walks hold a `Band`, never a `Tol`
(the distance-walk lane's finding: `half_angle::subdivision`,
`curve_face::{cross, pose}` and every caller above them take a band).
The reach is read once where a `Tol` is held and handed down as a value
beside the band, as `RigidMotion::least_turn(…, band, tol)` hands
`Some(tol.rounding_reach())` to `least_turn_minted` and
`editor-core`'s `mate::value::past_rounding_reach` takes its `tol`.
`Band` gets no reach door, and nothing computes a reach off a band's ε
and K: a band can be padded or angular, so that would be a second home
for the run's tolerance ("Float rounding": the reach "is read through
one `Tolerance` door, never a site's own constant"). The rejected
alternative, a `Band::rounding_reach()` defined on linear bands, is the
smaller diff.

**Cost of the ruling:** a public signature change of
`curve_face::cross` / `pose` and their callers, on GERM's, SPLICE's and
topo's ground. The distance-walk lane sends the list of callers and
which already hold a `Tol`; this row is specified from it.

Parked on the distance-walk unit, which it stacks on.
