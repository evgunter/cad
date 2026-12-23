---
id: the-one-arc-walk-costs-a-cone-bites-section-twice-what-it-did
kind: issue
title: The ℝ³ one-arc walk costs a marched section's tube certificates about twice what it did on 12-14: twelve seconds of a 1e-12 cone bite's forty-four
status: open
opened: 2026-12-23
priority: P2
cost: E
---

Found by SCALAR lane `scalar/a-foot-reads-its-carriers-scale-once` on 2026-12-23, looking for what is left of a slow row once the foot's own cost is gone.

## Measured

`sweep::all cone_operand_rows::the_bite_rides_the_carried_cone_cylinder_section` at ε 1e-12, `sweep`'s `all` at opt-level 1 with the test crate at 0, alone on one machine:

| tree | wall |
|---|---|
| `78165e506` (12-14) | 31.2 s |
| PR 9203's merge `7e6ff5b63` with the lane's fix on it | 31.5 s |
| main `6fbcbd9ec` (12-23) with the lane's fix on it | 43.7 s |

Stack samples (45 on the first tree, 60 on the last), scaled to those walls: `certify::probe_tube_analytic`, and the `ssi::one_arc` walk that is nearly all of it, stand in 12 s on the first and 24 s on the last. Every other reader of the section is within a few seconds of what it was. On the last tree 12 s of the walk is in `one_arc::image_with`.

## Bisected on PR 9541

The same row, each tree timed twice in alternation on an idle machine. "Readings" is how many boxes the walk reads by its Krawczyk image, counted.

| tree | wall | readings |
|---|---|---|
| `78165e506` (12-14) | 31.2 s | 1,694,867 |
| `f0cd2bba0`, the first parent of PR 9541's merge | 60.5, 59.5 s | 1,694,867 |
| `65a5874e5`, PR 9541's merge | 65.4, 65.7 s | 2,516,431 |

(The last two carry the foot's own cost, about 25 s, which the fix above removes; both carry it alike.)

- **PR 9541 is 5.5 s of the twelve.** Its walk narrows each crossing it finds until a round halves neither side (`one_arc::narrowed`): 210,901 narrowings, and 48% more readings than before it. Its fold test (`fold_piece`) is asked 957,363 times and stood in none of 60 stack samples.
- **The rest, about 6 s, is not PR 9541, and no merge is named for it.** Between 12-14 and its parent the walk reads exactly as many boxes, yet the samples put it at about 18 s there against about 11 s. So a reading probably got dearer; `ssi/enclose.rs`, which each reading evaluates, changed by some 1,400 lines in that week. The samples are few (45 and 60), so this is a lead and not a finding.

## Fix

For PR 9541's part: a narrowed box is read where two crossings may be one (`distinct`) and where a link asks whether a crossing lies in the next box. Narrow only a crossing whose box as first found leaves one of those open, instead of every crossing found. For the rest: time one box's reading at the two trees, then bisect `ssi/enclose.rs`. No verdict should move.

Reproduce: `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --ignore-default-filter -E 'test(=cone_operand_rows::the_bite_rides_the_carried_cone_cylinder_section)'`.
