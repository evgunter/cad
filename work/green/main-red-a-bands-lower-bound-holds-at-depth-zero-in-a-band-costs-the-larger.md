---
id: main-red-a-bands-lower-bound-holds-at-depth-zero-in-a-band-costs-the-larger
kind: issue
title: main red: m10_5_clearance_interval's a_band_costs_the_larger_of_its_bounds_not_their_sum reads its lower bound HOLDS at depth 0 where it pins a depth refusal
status: open
opened: 2026-12-12
priority: P2
cost: E
---

(Filed by BOXFINISH's plain-box lane, 2026-12-12.) The slow row
`m10_5_clearance_interval::a_band_costs_the_larger_of_its_bounds_not_their_sum`
(`crates/editor-core/tests/m10_5_clearance_interval.rs`, its first
assertion near line 1586) is red on main at `6de718b296` (run alone in a
worktree of main, the CI profile):

    the lower bound runs out of depth: HOLDS over the whole box and both carrier windows
      1 candidate pair(s); 1 discharged (0 of them vacuously, off the face, 0 by a local certificate, 0 by kind), 0 violated, 0 within, 0 refused, 0 split, 0 abandoned
      discharged at cell diameters 2.24499443206437 … 2.24499443206437 (deepest subdivision 0)

The row pins that `≥ 0.5 − 2·escalate` over the tube's walls (0.5 apart)
runs out of cell depth at a depth dial of six; main now discharges it at
the root. Whether that is a sharper reading (the row re-cut at a bound
closer to the gap) or a discharge that is too eager (a lower bound
inside the escalation band proved at one cell) is the first thing to
read. Not measured further.

