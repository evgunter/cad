---
id: a-composite-near-pass-beside-a-spans-stop-is-answered-with-no-meeting-and-no-window
kind: issue
title: a ring composite's near pass a little short of its span's stop, within the zero band, is answered with no meeting and no window
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P0
cost: M
refs: []
---


Filed by SPLICE's gap-end lane, 2026-12-23, from the PR gate of `splice/gap-end-escalates` (PR 9793), where the fuzz row drew it.

## The finding

`curve_face::composite::window_rows::random_near_passes_answer_windows_that_hold_what_the_walk_did_not_read` fails with `CAD_FUZZ_SEED=0x7c59100683eba82f CAD_FUZZ_EFFORT=1`:

> case 5 eps 1e-6 offset -1.3183506023523605e-7: t 0.9999866666666667 within the zero band is in no window ([], [])

A random cubic spline over `(0, 1)` against a tilted plane raised to pass `0.13ε` short of the carrier's lowest point, which stands just short of the span's stop. `cross` answers `Ok` with no meeting and no window, while the carrier at `t = 0.9999867` lies within the zero band of the plane and farther than `2Kε` from either end's point: a near pass inside the band, read by nothing. That is a silent answer, not a refusal.

The row fails alike on main (`2fdfa6f2e74`) and on the branch's head, so it is not the gap-end unit's change; the fuzz row draws a fresh seed each run, so main's gate passes it on most seeds.

## What would close it

Find where the walk drops the pass (the composite's descent past the stretch it reads clear, or the stop's piece): the pass must come back as a touch meeting or a window over it. Then pin the seed's carrier and plane as a deterministic row beside the fix.

## Band

P0, not P1 (PR 9793's review, 2026-12-23): a carrier within the zero band answered `Ok` with no meeting and no window is a live silent wrong answer, the class the gap-end P0 closed, on the composite door. No measured rarity stands against it: the one draw is the fuzz row's, and how often a seed draws it is not measured.

## Closed 2026-12-24: the walk answers, and the row's oracle was wrong

`cross` answers the seed with one meeting, at the span's stop
(`OnSpan::End(Stop)`, `t = 1`). The row prints `([], [])` because it lists
the meetings inside the span only. It excused a sample near an end by a
chord of `2Kε`, and this carrier comes down at a grazing slope, so it is
within the zero band for about 40ε of arc before the stop. All of that run
is the end's one meeting (C5's end rule).

The oracle now asks for the end's meeting, and for the carrier to be within
the zero band all the way from that end to the sample. It passes the seed
and 6,000 drawn cases, of which the old one failed 3, and is red where the
walk drops an end's meeting and the table's owed-end check
(`CrossRead::EndOwed`) is off. The pinned row is
`a_grazing_run_short_of_the_plane_is_its_ends_meeting`, red where the walk
alone drops it.

Measured beside the fix, with a harness that is not in the tree: 53,425
cubics, half of them rational, with a dip beside either end or a grazing
slope at it, against a plane, sphere, cylinder, cone and torus, at the least
ε, 1e-9 and 1e-6. Every nearest approach within the zero band was found or
in a window, and no meeting was found where there is none.
