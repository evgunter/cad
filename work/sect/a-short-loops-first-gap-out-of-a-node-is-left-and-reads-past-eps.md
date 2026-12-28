---
id: a-short-loops-first-gap-out-of-a-node-is-left-and-reads-past-eps
kind: issue
title: A short loop's arc stands up to 3 ε off the section beside its node, and a rod on a cone tens of ε at 1e-11
status: open
opened: 2026-12-28
priority: P1
cost: M
---

Found by a reviewer of PR 11224 (`review-11224-r1/sixth/`, branch
`sect/review-11224-r1` at e0a0bbff6, whose probe `nodes_main.rs` draws the
poses). Main stands further off on each pose named here. It is the same kind
of answer as
`a-one-span-branch-is-carried-hundreds-of-eps-off-its-section-at-a-small-angle`:
certified against each surface, and past ε from where they meet.

## What

The gaps by which an arc leaves a node are not measured (`graded_out`,
`crates/geom-brep/src/ssi/refine.rs`), since a state settled beside a node
stands off the branch by its rounding over the surfaces' sine. Two sets of
poses are left past ε by it:

- **A short loop.** The plane `z = 0` against `z = a(y² − s²x²(1 − x/m))` on
  `|x|, |y| ≤ 1`, at ε 1e-6. The first gap is left while one of the next four is
  as long, and on a loop of some fifteenth of the wall's half-width it can be
  nearly the longest. Of 120 poses, 55 are carried and 3 stand past ε:

  | seed | `s` | `m` | `a` | off, in ε | main |
  |---|---|---|---|---|---|
  | 40 | 1.025 | 0.0982 | 5.73e-2 | 2.94 | 11.16 |
  | 56 | 1.364 | 0.0692 | 4.77e-2 | 1.61 | 14.07 |
  | 92 | 1.299 | 0.0532 | 8.33e-2 | 1.10 | 4.31 |

- **A rod touching a cone from inside, at ε 1e-11.** Of 40 poses 3 are carried,
  and 2 stand past ε: seed 30 (half-angle 0.99967, rod 0.44011, 0.79947 down the
  axis) 86 ε at 2.1e-4 from the node (main 11,317), and seed 19 1.6 ε at 7e-7
  from it (main 538). The rest refuse, on main too. At 1e-9 none of 120 is past
  ε.

## Tried

Measuring the first gap unless one of the next four is four times as long: no
loop stands past 0.03 ε, and five that are carried otherwise (seeds 44, 55, 61,
62, 92) refuse as `PadsMeet` with their work spent. Leaving no gap at all loses
52 of the 111 rod poses carried at 1e-9, 46 or more of them because the arc's end
turns off its ray (`Desync`), the others past 20 s.

## Done when

No pose above is carried past ε, and none that main carries is refused, with a
row beside `a_crossings_arcs_stand_within_eps_of_the_section`
(`crates/geom-brep/tests/cone_pair_section.rs`).
