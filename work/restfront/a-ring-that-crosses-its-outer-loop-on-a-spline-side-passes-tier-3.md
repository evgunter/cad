---
id: a-ring-that-crosses-its-outer-loop-on-a-spline-side-passes-tier-3
kind: issue
title: check 9 reads two loops of a planar face on lines, circles and ellipses only, so a solid whose hole runs out through its plate's side on a spline rim finishes
status: closed
opened: 2026-12-23
priority: P0
cost: M
closed: 2026-12-24
refs: [the-loop-crossing-arm-skips-spiric-nurbs-and-periodic-edges, check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges, a-ring-that-crosses-its-outer-loop-on-an-ellipse-or-spline-side-passes-tier-3, tier3-never-checks-a-planar-loop-is-simple]
---

**A closed solid whose hole runs 0.4 out through its plate's side on a
spline rim finishes**, at ε 1e-6, 1e-9 and 1e-12, and so does one whose
spline hole runs into another hole. The ellipse half is closed
(`a-ring-that-crosses-its-outer-loop-on-an-ellipse-or-spline-side-passes-tier-3`).
The bodies are in `crates/sweep/tests/walls_of_one_solid_that_cross.rs`,
`a_wall_bowed_through_the_outline_on_a_flat_cap_is_found`, which takes a
refusal or `clearance::embedded`'s `Crosses`.

Check 9's arm 5 (`validate::spans_meet`) reads two loops' edges through
`geom_brep::curve_pair::meet`, on the carriers `validate::reads_carrier`
names: line, circle and ellipse. A spiric, NURBS or periodic carrier's
method is a walk (`geom_brep::curve_pair::method`). Naming them there is
the whole change to arm 5.

**The other half of the same gap is one loop against itself**:
`the-loop-crossing-arm-skips-spiric-nurbs-and-periodic-edges`, for an
outline that crosses itself on a spline side. PR 10556 closes it: its arm
(`crates/topo/src/loop_crossing.rs`) reads every carrier, and asks
`curve_pair::apart_past_ends` before `meet`.

**It cannot be made alone, because the walk would refuse honest bodies.**
Two splines that run side by side use up `meet`'s budget
(`MeetFault::Unsettled(Exhausted)`) though they stand apart. On the reader
alone, opt 1, ε 1e-9, two clamped cubics round a circle of radius 1 over
6 rad, the same ±0.02 wave on both, the second moved out by the gap:

| spans | gap 0.05 | 1e-3 | 1e-5 | 1e-7 |
|---|---|---|---|---|
| 1 | apart, 2 ms | apart, 18 ms | exhausted, 20 ms | exhausted, 13 ms |
| 8 | apart, 8 ms | apart, 10 ms | exhausted, 12 ms | exhausted, 12 ms |
| 32 | apart, 12 ms | exhausted, 22 ms | exhausted, 22 ms | exhausted, 27 ms |
| 128 | apart, 48 ms | exhausted, 62 ms | exhausted, 70 ms | exhausted, 72 ms |

**A 1 mm skin on a metre-long spline profile has to finish.** Raising the
budget is no cure. Reading the pair a piece at a time, each within its own
budget, is the likely one: two spans are apart where every two of their
pieces are. A lower bound on their distance, asked before the search, is
another.

With the test open to every carrier (on PR 9830's branch), no pair on a
spiric or spline was refused in topo's and sweep's rows: 48 pairs with a
spiric at ε 1e-9 in the per-PR set, and 4,917 with a spiric and 144 with a
spline in the part of the slow set that ran (1,569 of 2,264 tests, stopped
at 8 s each). The costliest, a torus section's spiric edge against a line,
took 32 ms at opt 1. None held two splines.

Rows it needs: the bodies above refuse; the thinnest skin that has to
finish does; a body that check 9 refuses `RingContactUnread`, if any still
reaches it.

## Who builds it (2026-12-24)

SECTARMS builds this row: a reader that shows two spans in one plane
apart, in `geom_brep::curve_pair`, and the ring arm that asks it.
RESTFRONT takes one loop against itself
(`the-loop-crossing-arm-skips-spiric-nurbs-and-periodic-edges`) on the
same reader. (RESTFRONT orchestrator)

## Closed: check 9 reads two loops on every carrier

Arm 5 (`validate::spans_meet`) goes through RESTFRONT's door
(`census::meet_or_apart_unlogged`): a pair whose method is a walk is first
asked whether it stands apart (`geom_brep::curve_pair::apart_past_ends`),
and any other pair is asked that where its reading refused. The list of
carriers (`validate::reads_carrier`) is gone.

The bodies above refuse on a spline as on a circle
(`a_wall_bowed_through_the_outline_on_a_flat_cap_is_found`), and a plate
six metres long with a tenth of a millimetre between two splines finishes
(`a_thin_skin_between_two_splines_finishes`).

What the reading leaves is refused and never passed: two long splines a few
bands apart (`long-splines-side-by-side-a-few-bands-apart-refuse-at-check-9`).
