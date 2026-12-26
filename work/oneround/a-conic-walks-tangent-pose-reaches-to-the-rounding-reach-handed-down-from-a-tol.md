---
id: a-conic-walks-tangent-pose-reaches-to-the-rounding-reach-handed-down-from-a-tol
kind: unit
title: The conic doors' root slacks go, since a crossing's root is placed and its place is not tested
status: closed
opened: 2026-12-11
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
refs: [9001, world-difference-chains-exceed-the-admission-floor-at-the-diagonal]
closed: 2026-12-26
branch: oneround/conic-root-slacks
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

## Re-scoped, 2026-12-19 (orchestrator)

The walk unit landed (PR 9591), with PR 9001's sentence. The premise above no longer holds:
- **The tangent pose is withdrawn.** It was dropped in 9001's round 16: a crossing's root is placed per PR 9181, with no test of its place, so the pole's reach does not apply to it.
- **The `Tol` threading is done.** The walk lane threaded the run's `Tol` through 57 production signatures (log, 2026-12-15).

What is left is the root slacks on main after PR 9591: `circle_torus_root_slack` (`curve_face/circle_torus.rs:533`) and the quadric doors' slack, including `conic_quadric_cone_root_slack` (`conic_quadric.rs:470`). Under PR 9181 a root's place is not tested, so these meters are owed removal, not a reach. The cone door follows later (Ev, 2026-12-13), so its slack may stay until the cone's walk does. Re-specify the row from these before dispatch.

## Order, 2026-12-24 (orchestrator)

It follows `world-difference-chains-exceed-the-admission-floor-at-the-diagonal`, which edits the same doors, and goes to the same lane.

## Closed

A circle against a sphere keeps its closed form, which is its residual's
own, and loses the meter. Every other first-harmonic crossing (a wall, an
ellipse on a sphere, a cone near square) and the torus's parallel arm
had closed-form roots of a curve that drops an in-band term, a second
harmonic or a tilt: with the meter only deleted they would stand
thousands of bands along the arc from the crossing. They are placed on
the surface's own residual instead, between two points the pose had
already decided on either side of it (`half_angle::placed_between`), so
each root is `Proposed` with the bracket that proves it.

Measured against the exact oracle on 180,000 shallow and ordinary poses,
60,000 per ε, base `ad04cf3eee`; no answer wrong and none newly refused.
Refused before and answered now, on the whole turn:

| family | 1e-9 | 1e-6 | least ε |
|---|---|---|---|
| circle × torus, parallel | 3,290 | 2,697 | 4,456 |
| circle × wall | 4,595 | 3,647 | 5,252 |
| ellipse × sphere | 4,965 | 4,407 | 5,366 |
| circle × sphere | 0 | 0 | 2,976 |
| ellipse × wall | 5,247 | 4,745 | 5,505 |
| circle × cone, near square | 3,829 | 2,917 | 5,210 |

On an arc of each, `cross` is as clean but on the cone at 1e-6: nine arcs
leave an end unread that owes a meeting or a refusal, seven
of them on the base too
(`work/splice/an-end-dropped-on-a-cone-is-answered-with-no-meeting-for-the-owed-end-check-reads-none.md`).

`conic_quadric_cone_root_slack` stays, on the cone's half-angle ladder and
through its apex, until the cone's walk.

`profile::seg`'s `on_one_line_charged` went with it: its reading is held
by `profile::admission_family_rows`' two-segment family inside the box,
and nothing is promised past it.
