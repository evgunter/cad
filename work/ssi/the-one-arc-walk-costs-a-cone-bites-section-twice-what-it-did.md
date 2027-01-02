---
id: the-one-arc-walk-costs-a-cone-bites-section-twice-what-it-did
kind: issue
title: The ℝ³ one-arc walk costs a marched section's tube certificates about twice what it did on 12-14: twelve seconds of a 1e-12 cone bite's forty-four
status: closed
opened: 2026-12-23
priority: P1
cost: E
closed: 2026-12-26
branch: ssi/walk-cost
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

## 2026-12-23: the same walk on a ball and a cylinder, by instructions (SECT lane)

ball ∪ rod (a unit ball and `cyl(0.1, 0, r 0.3, z −2..2)`), default ε,
`--release`, callgrind, `one_arc_r3` inclusive in 10⁹ instructions. Every
tree in the table was built. The walk asks 1,988 faces for two walks and
3,976 for four.

| tree | walks | instructions |
|---|---|---|
| `fa2c927896`, first parent of PR 7776's merge | 2 | 0.47 |
| `1ca93cd852`, PR 7776's merge (12-10) | 4 | 2.23 |
| `78165e506` (12-14) | 4 | 2.23 |
| `907fb945c5`, first parent of PR 9325's merge | 4 | 2.23 |
| `c7aaae1b81`, PR 9325's merge (12-14) | 4 | 4.51 |
| `f0cd2bba0`, first parent of PR 9541's merge | 4 | 4.52 |
| `65a5874e5`, PR 9541's merge | 4 | 6.16 |
| main `e2082bc52` (12-23) | 4 | 6.16 |

- **The dearer reading this row could name no merge for is here too**,
  2.23 → 4.52 at the same count of faces. **It is
  PR 9325**, whose two sides differ by all of it. Of the 2.29, 2.14 is in
  `ssi::enclose::implicit_enclosure` (1.17 → 3.31), and 1.36 of that is
  `Radial::over`, the cylinder's form that PR added. The cone bite's own
  row was not timed on those two trees.
- PR 7776's step is before this row's first tree. It added the second pair
  of walks, the narrow rung's, which has its own row:
  `a-carried-ball-sections-narrow-rung-is-walked-as-one-arc-after-its-tube`.

## 2026-12-23: re-banded P1

A blocker of `work/sect/a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build.md` (P1), which is parked on it: 17 % of the main thread's instructions
of ball ∪ rod once PRs 9957 and 9707 are in (that row's 2026-12-23
section). (SECT orchestrator)

## 2026-12-24: this row's levers are the narrow rung's only ones (SSIARITH lane)

`a-carried-ball-sections-narrow-rung-is-walked-as-one-arc-after-its-tube`
found nothing of the tube's walk that the narrow rung's walk could
reuse. The two walks share no box. What would cut the narrow proof
without changing its claim is this row's. In ball ∪ rod at the default ε
(main `3c43114fe1`, callgrind), the narrow proof is 3.98 × 10⁹. Of that,
the narrowing of each isolated root (`one_arc::narrowed`) is 0.44 and the
folds' narrowings 0.15, which together are 15 %. The cylinder's form
(`Radial::over`) is 1.00, or 25 %. The whole op is 35.39 × 10⁹, and
`one_arc_r3` over all four walks is 6.21 of it.

## 2026-12-26: closed on the figure (`ssi/walk-cost`)

**The "1e-12" figures above were taken at an ε that is not known.** 1e-12
is below the least ε a run admits (`.config/least-eps`, 1.37e-12), and such
a run falls back to another ε without stopping.

Both parts named here are cured, stacked on PR 11224:

- **Narrowing.** The count and a link read the enclosures as they were
  found, and narrow only the crossings that leave their question open.
- **The reading.** The mean-value form has formed the gradient over a face
  piece, and the value at its centre, by the time it has the piece's value.
  The walk threw both away and formed them again: five evaluations of the
  cylinder's form a piece, and now two, or three where the piece's middle
  rounds two ways. The enclosures are the same, bit for bit.

All the one-arc walks of an operation, callgrind, `--release`, 10⁹
instructions, PR 11224's head against this branch. The rows are the
operations of `a-carried-ball-sections-narrow-rung-is-walked-as-one-arc-after-its-tube`'s
last section:

| | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| ball ∪ rod | 0.68 → 0.26 | 1.94 → 1.08 | 2.59 → 1.38 |
| the cone bite | 1.44 → 0.68 | 2.98 → 1.58 | 4.40 → 2.22 |
| ball ∪ donut | 4.17 → 2.14 | 9.54 → 5.75 | 13.08 → 7.25 |

What is left of the walk is mostly the narrow rung's, and goes by how many
links that rung reads, which is that row's question.
