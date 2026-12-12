---
id: main-red-a-rim-arc-beside-a-bent-spline-wall-escalates-pierce-curvature
kind: issue
title: main red: a_rim_arc_beside_a_bent_spline_wall_is_taken_on_the_cylinder fails on main with a PierceCurvature escalation
status: closed
opened: 2026-12-07
priority: P1
cost: M
closed: 2026-12-09
---


Found by the FULL review of PR 8688 (HELDRECORDS `rim-wrap`, 2026-12-07),
running `sweep`'s slow set on the PR's merge base and on its head.

## Measured

`crates/sweep/tests/a_rim_arc_on_a_cylinder_beside_a_spline_wall.rs`
`a_rim_arc_beside_a_bent_spline_wall_is_taken_on_the_cylinder` (slow
set) fails on both sides with a `BooleanError::Escalated` whose decision
is `PierceCurvature`. So it is red on main, independent of PR 8688.
The reviewer reported it; this lane did not re-run it (it costs several
hundred seconds per union in a debug build, see
`work/ssiedge/a-plane-nurbs-description-that-refuses-tube-straddles-spends-ten-minutes.md`).
The rows that name the test (that SSIEDGE row on its cost, and closed
SPLICE and GAUGE rows) pin it at the description's `TubeStraddles`, not
at this escalation, so no open row names this red.

## Done when

The row is green on main at the default ε, or re-pinned to what main
does, with the reason the union now escalates `PierceCurvature` before
the description it was pinned at.

## 2026-12-07 — it now hangs (PR 8688's delta review)

On main cb8398482 and on PR 8688's head, the row no longer fails in
about 30 s. It hangs: it was killed at 608 s on base and at 1530 s on head.
Whatever owns the fix should read both the escalation and the hang.

## Closed (2026-12-09)

Green on main at the default ε with no change. Hosted probe 48257580251
on main `345203dda5` (`sweep`, slow set, default ε): the row passes in
398 s, both unions stopping at the pinned `TubeStraddles` description.
At 1e-12 it passes too (probe 48260411765, 1375 s). At 1e-6 both orders
escalate `PierceCurvature` on `bool_pierce_sector_side_curved` with a
valid margin, `1.397e-6`, inside the band `[1e-6, 1e-5]` (probes
48260382409, 48267965077): the charge PR 8579 added, read at a real
number the coarse band cannot decide and the finer bands do. That is
the band refusing as it should, no wrong answer, so the row pins it at
ε 1e-6 alone, by its margin to three figures and its band
(`crate::common::escalation::in_band_on`), so a poisoned (`Invalid`)
charge, the red this row was opened for, fails the pin. No fix row is
filed.

**The 1e-6 row was red before 8579 too, untracked.** In nightlies
47483587819, 47580649805 and 47599050292 it stopped at the minted
edge's description, `DescriptionUncertified { Escalated { check:
Transversality } }` on `curved_nurbs_transversality` at a valid margin
of `2.92e-6` in the same band. Since 8579 the union stops earlier, at
the sector side's charge. The pin replaces an untracked in-band refusal
with an earlier one, both honest.

**Its cost at 1e-12** (1375 s alone, near the nightly's 1800 s per-test
cap) is evidence on SSIEDGE's cost row, and the row starts first in the
1e-12 legs.

**The escalation.** The nightlies' junit bracket it: at `277805638c`
(run 47599050292) the row passed at the default ε in 474 s; at
`059359cd12` (run 47756289266) it failed in 2.7 s with
`Escalated { PierceCurvature, MarginDiag(Invalid),
bool_pierce_sector_side_curved }` at every ε. That is the payload
SPLICE's PR 8693 (`splice/klein-wall-3-invalid-pierce-margin`, merged
`d3e7d02b1f`, 2026-12-07) traced to PR 8579 (`34ebbacc2e`, in that
window): the sector-side charge read `min_radius_of_curvature`, poison
(NaN) on a spline face, and settled the side on a non-number. PR 8693
reads the spline chart's certified arm instead. Settled by reading (the
same predicate, the same `Invalid` margin, the cause on a spline face as
here), not bisected by probe.

**The hang.** Not a hang: once PR 8693 landed, the row's unions reach the
`TubeStraddles` description again, whose cost is the SSIEDGE row's
(`work/ssiedge/a-plane-nurbs-description-that-refuses-tube-straddles-spends-ten-minutes.md`:
about 1550 s for the two unions in a local debug build, 302–455 s
hosted). The 608 s and 1530 s kills were local debug runs stopped short
of that. The test terminates on the hosted runner (398 s) and is in the
slow set already, so nothing gates on it per PR; its cost stays on that
SSIEDGE row.
