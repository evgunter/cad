---
id: a-composite-near-pass-beside-a-spans-stop-is-answered-with-no-meeting-and-no-window
kind: issue
title: a ring composite's near pass a little short of its span's stop, within the zero band, is answered with no meeting and no window
status: open
opened: 2026-12-23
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
