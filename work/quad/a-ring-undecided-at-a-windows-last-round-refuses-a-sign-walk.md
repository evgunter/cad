---
id: a-ring-undecided-at-a-windows-last-round-refuses-a-sign-walk
kind: issue
title: A ring, or a one-loop sphere face's side, undecided at a window's last round refuses the sign walk while rounds remain
status: open
opened: 2026-10-22
priority: P0
cost: M
---


## What

`geom_brep::props::quad::cylinder_cut_face_rounds` and
`geom_brep::props::spiric::rim_face_rounds` read every ring's winding
(`props_ring_winding`) at whichever round a window returns. Since the
fix for
`an-undecided-ring-at-the-first-converged-round-refuses-instead-of-refining`,
a ring the converged enclosure leaves straddling the band refines on
while the WINDOW has rounds (`quad::Run::ringed`). At the
window's own last round the escalation still stands, though the
schedule has rounds left: an `Open { end: OpenEnd::Window }` would
hand back an enclosure that encloses the face's flux only if the ring
is a hole, and `RoundOutcome` has no outcome for "no enclosure at this
round, resume at the next".

So the whole schedule (`RoundWindow::SCHEDULE`, `mass_properties`)
measures a face the single-round windows refuse. Measured on the
witness row
`props::quad::cylinder::tests::a_ring_undecided_at_the_first_converged_round_refines_on`
(a 2 × 1 chart rectangle with a circular hole of radius 1e-5 or 2e-6
about `(1, 0.2)`, 3e-7 about `(1, 0.95)`, 3e-8 about `(1, 0.2)`):
`RoundWindow::at(0)` escalates `props_ring_winding` on all four,
while the schedule measures `2 − π·r²`. Probed per round on main
before that fix, rings of radius 3e-8 to 3e-7 off the anchor level
escalated at `at(k)` for k up to 2–4 and converged with the ring
decided from k = 3–5 on.

`topo::props`' sign walk (`walk`, `RoundWindow::at(round)`) and
`target_walk` drive the face one window at a time, so a face like the
witness reaches them as a hard refusal at round 0. Whether a body the
kernel builds reaches that state is unmeasured.

## The shape of a fix

An outcome for a window that ends on an undecided in-band decision
with rounds remaining, carrying no enclosure and the round to resume
at; the walks then treat the face as unsettled at that round (no sum
can settle without it) and resume it, and the reporting walk
escalates only at the schedule's end.

## Re-checked on main `9267d3ae` (QUAD tracker sweep, 2026-10-27)

Still holds. `RoundOutcome`, `OpenEnd` and `target_walk` are gone
(PR 5628), but the gap is unchanged. `Run::ringed`
(`crates/geom-brep/src/props/quad/run.rs:391`) refines an undecided
ring only while `round < self.window.last`, and its doc (`:385`) cites
this row: `LaneRun` has no end for an enclosure whose rings are
undecided. The one-round windows are now `walk_set`'s
(`crates/topo/src/props.rs:877`, `RoundWindow::at(round)`) and round
0's (`:982`). The ringed lanes are `cylinder_cut_face_rounds`
(`props/quad/cylinder.rs:303`) and `rim_face_rounds`
(`props/spiric.rs:841`). The fix's shape now reads: a `LaneEnd`
for a window that ends undecided on its rings with rounds left, which
`walk_set` resumes.

## Under the question budget (`quad/widest-first`, PR 7884)

`Run::ringed` now refines an undecided ring past a window's last round
while the next round fits the call's budget, and `topo`'s walk hands
each whole-face window its round's cost plus an equal share of what the
batch left (`batch_reads`). Round 0 is still the gap: the reading
(`FaceRead::Zero`) asks `RoundWindow::at(0)`, whose budget is 0, so a
ring undecided at round 0 escalates there whatever the question has
left, as on main. Measured on the witness row
`props::quad::rotational::tests::a_ring_undecided_at_the_first_converged_round_refines_on`
(its three rings, radius 3e-5 at 0.2 and 0.95, 2e-5 at 0.95):
`RoundWindow::at(0)` escalates `props_ring_winding` on all three
(288 units run), and `RoundWindow::at(0).within(4096)` decides each past
round 0: at round 1 at ε 1e-9 (864 units, `Accepted(Refinable)`), at
round 2 at 1e-6 (2016 units). The row now pins both. A fix
lets the reading spend past round 0 on a ring, against the question's
budget, which the reading is measured before it knows.

## Merged from a-one-loop-sphere-face-undecided-at-a-windows-last-round-refuses-a-sign-walk

A sphere face with ONE loop meets the same end with no ring. It is asked
both its loop's outside as a hole (`props_ring_winding`) and its area as
its whole (`props_chart_area_side`), through `require_sphere_sides`, and
`Run::ringed` lets the escalation stand at the window's last round. The
cylinder and the torus do not ask a one-loop face that way.

### Witness (PR 6808's head)

The sphere fixtures of
`props::quad::rotational::swap_rows::sphere::tiny_and_near_full_faces_hold_or_refuse`
(ball radius `0.7`, the circle `tilted(ball, (1.0, 0.2), θ, _)`, its
image projected), read at `RoundWindow::at(k)` for `k = 0..5` and at the
schedule, on PR 6808's head (whose sphere sides read is main's,
refactored without a change of value):

| face | escalates at | schedule |
|---|---|---|
| disc `θ = 1e-2` | `at(0)`, `props_chart_area_side` | measures |
| disc `θ = 1e-3` / `1e-4` | `at(0..1)` / `at(0..2)`, `props_chart_area_side` | measures |
| sphere less disc `θ = 1e-2 … 1e-4` | `at(0)` … `at(0..2)`, `props_ring_winding` | measures |
| sphere less the polar cap `θ = 1e-5` | `at(0..4)`, `props_ring_winding` | measures |
| sphere less the polar cap `θ = 1e-6` | `at(0..5)`, `props_ring_winding` | measures |
| disc of radius `π − 1e-2` / `π − 1e-3` | `at(0)` / `at(0..1)`, `props_ring_winding` | measures |

A disc of `θ = 1e-5` or less is `DegenerateFace` from `at(4)` on and
under the schedule; that is not this row. The cylinder's one-loop
harmonic disc (`rectangle_with_circle`'s ring alone, radius `1e-1` to
`1e-6`) decides at every `at(k)`.

A narrower fix for this half alone: read the one-loop sphere face's side
as a count window, the way the torus's is, which no window end can leave
undecided.

## Bodies the kernel builds reach it (2026-12-26, `splitdoor/sphere-cut-in-splines`)

**A small second hole in a drilled ball refuses**, wherever it is. P0 is
proposed, for QUAD to confirm: a normal verb broken on normal geometry. The
result refuses `ResultInvalid { [VolumeUncomputable { source: Face { source:
Escalated { predicate: FaceRead::RingWinding, .. } } }] }`.

Measured at ε 1e-9 on the unit ball poled on `y` (seam on `z = 0, x > 0`),
less the radius-0.3 cylinder about the line `y = −0.4, z = 0`, `x ∈ [0.2,
2]`, and then less the half-space `p·d ≥ cos θ`, `d` at (latitude, azimuth
from the seam) = (0.35, 0.2), (0.6, 2.2), (−0.2, 3), (0.9, 4), (−0.7, 5):

| half angle θ of the small cap | refused |
|---|---|
| 0.06 | 5 of 5 |
| 0.10 | 2 of 5, at (0.6, 2.2) and (−0.7, 5) |
| 0.14 | 0 of 5 |

The review of PR 11525 read 5, 3 and 0 at five spots of its own, and 4, 3
and 0 on a ball with two bores of radius 0.25.

A cap that a single spline loop bounds is no different: the ball ∩ the
radius-0.5 cylinder about the line `y = 0.1, z = 0.05`, `x ∈ [−2, −0.3]`,
less the cap of half angle 0.12 about latitude 0.05 on `−x`, reads the mean
width in `[−0.244, 0.073]`. At 0.3 it builds.

It is not the sphere cut-in's. A small ball in place of the half-space whose
own seam crosses the unit sphere takes no cut-in, and refuses alike on
`2c82a2e54`.
