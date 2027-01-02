---
id: the-gaps-left-unmeasured-out-of-a-node-stand-a-branch-past-eps
kind: issue
title: The gaps left unmeasured out of a node stand a loop's arc up to 5 ε off its section, and a thin rod's on a cone up to 86 ε at 1e-11
status: open
opened: 2026-12-28
priority: P1
cost: M
---

Found by a reviewer of PR 11224 (branch `sect/review-11224-r1` at af2ff406c:
`review-11224-r1/sixth/nodes_main.rs` draws the poses, and
`review-11224-r1/seventh/compared.txt` lists them one by one). Main stands
further off on each pose that both carry. It is the same kind of answer as
`a-one-span-branch-is-carried-hundreds-of-eps-off-its-section-at-a-small-angle`:
certified against each surface, and past ε from where they meet.

## What

The gaps by which an arc leaves a node are not measured (`graded_out`,
`crates/geom-brep/src/ssi/refine.rs`), since a state settled beside a node
stands off the branch by its rounding over the surfaces' sine. A left gap is
judged by the lengths of those after it, and some are long enough for the
cubic's own miss to pass ε. Of 120 poses each, at 450444705d and on main
(e76e242cf):

| poses | ε | carried | past 1 ε | worst, in ε | main carried | main past 1 ε | main worst |
|---|---|---|---|---|---|---|---|
| a loop through a node | 1e-6 | 55 | 3 | 2.9 | 62 | 22 | 17.8 |
| a loop through a node | 1e-9 | 71 | 23 | 5.1 | 69 | 69 | 176 |
| a rod touching a cone from inside | 1e-9 | 111 | 0 | 0.81 | 111 | 111 | 393 |
| a rod touching a cone from inside | 1e-11 | 11 | 10 | 86 | 11 | 11 | 11,317 |

- **A loop** is the plane `z = 0` against `z = a(y² − s²x²(1 − x/m))` on
  `|x|, |y| ≤ 1`.
  - At 1e-9 the worst are seed 62 (`s` 1.069, `m` 0.0955, `a` 0.162), 5.12 ε at
    7.6e-3 from the node, and seed 34 (`s` 1.240, `m` 0.2453, `a` 0.0385), 4.88 ε
    at 1.6e-2. It is the outermost left gap, the sixth, that misses. The left
    gaps' misses run from 0.002 to 0.315 and 4.76 ε, some tenfold a step, which
    is the cubic's and not the rounding's.
  - At 1e-6 they are seeds 40 (2.94 ε), 56 (1.61) and 92 (1.10), in the first
    gap: on so short a loop it is nearly the longest.
- **A rod at 1e-11**: the worst is seed 30 (half-angle 0.99967, rod 0.44011,
  0.79947 down the axis), 86 ε at 2.1e-4 from the node.

**At 1e-9 the loops stood nearer at 32660dd428**, before the cubic was knotted
at the samples: 69 carried, 2 past 1 ε, worst 1.96. There the same rods stood up
to 621 ε off.

## Tried

- Measuring the first gap unless one of the next four is four times as long, at
  1e-6: no loop stands past 0.03 ε, and five that are carried otherwise (seeds
  44, 55, 61, 62, 92) refuse as `PadsMeet` with their work spent.
- Leaving no gap at all, at 1e-9: 52 of the 111 rods that main carries are lost,
  46 or more of them because the arc's end turns off its ray (`Desync`), the
  others past 20 s.
- Leaving the first gap only, at 1e-9: 14 of the 111 are lost, all as `Desync`.

## Not tried

By the reviewer: measure a left gap whose miss stands well above the rounding
beside it, since a cubic's miss grows with the gap's length and the rounding's
falls.

## Done when

No pose above is carried past ε, and none that main carries is refused, with a
row beside `a_crossings_arcs_stand_within_eps_of_the_section`
(`crates/geom-brep/tests/cone_pair_section.rs`).
