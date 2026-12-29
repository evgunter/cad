---
id: a-seed-on-a-leaning-spike-narrower-than-a-step-is-passed
kind: issue
title: A march that starts on a spike narrower than its step, leaning over, can go round twice or spend its budget
status: open
opened: 2026-12-29
priority: P1
cost: M
---

The locus is a unit circle with a spike: `F = r − 1 − high·(1 − a²)³`,
`a = (y − lean·(r − 1))/wide`, so it leans over. The seeds are 120 points on
the spike and the arc beside it, each marched both ways
(`ssi::march`'s `march`, the row
`a_seed_on_a_spike_narrower_than_a_step_is_met_after_one_lap` with a lean).
Found by the third review of PR 11720, at 460f0dbc520, beside the rule of main
before that PR:

| ε | wide, high, lean | two laps | `StepBudget` | of those, the older rule closed one full lap |
|---|---|---|---|---|
| 1e-9 | 2e-3, 4e-3, 0.5 | 1 | 0 | 0 |
| 1e-9 | 2e-3, 4e-3, 1 | 6 | 0 | 2 |
| 1e-9 | 2e-3, 4e-3, 3 | 27 | 0 | 2 |
| 1e-9 | 2e-3, 1e-3, 5 | 3 | 0 | 1 |
| 1e-9 | 2e-4, 4e-4, 2 | 0 | 30 | 16 |
| 1e-6 | 2e-3, 4e-3, 1 | 0 | 18 | 4 |
| 1e-6 | 2e-3, 4e-3, 3 | 0 | 10 | 0 |
| 1e-6 | 2e-3, 1e-3, 5 | 0 | 7 | 0 |
| 1e-6 | 2e-4, 4e-4, 2 | 0 | 5 | 5 |

In all, 107 of these 2,160 marches go wrong, and the older rule closed 30 of
the 107 after one full lap. Upright spikes close after one lap. The older rule was wrong here too: it
refused others as self-crossings, and closed some at under a hundredth of a
lap.

**Cause, by reading.** A long step along the circle runs past the spike. It
crosses the seed's plane on the circle under the overhang, where its
approximant is on the locus, so the crossing is read and stands millimetres
from the seed. `meeting` answers that the seed is past, and nothing takes the
step shorter. An upright spike's seed has its plane cross under the foot, where
the approximant is off the locus.

**Not known.** Whether such a two-lap trace certifies; a trace that goes round
twice can (`a-carrier-that-runs-its-arc-twice-certifies`). No pair of surfaces
is known to make such a locus: the system here is written for the test.

**Fix.** Not designed. A lap that comes back beside its seed without meeting it
could be walked there by shorter steps.
