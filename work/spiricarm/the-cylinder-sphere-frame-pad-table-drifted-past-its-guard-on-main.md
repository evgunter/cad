---
id: the-cylinder-sphere-frame-pad-table-drifted-past-its-guard-on-main
kind: issue
title: cylinder_sphere_frame's MEASURED_PAD drifted on main up to 3.7x its entries, so a 4x guard sat at 0.91x
status: open
opened: 2026-11-12
priority: P3
cost: M
---

Filed by PCERT's lane on PR 6864 (its review's MINOR-3), whose own
share of the drift that PR re-measures.

## What

`sweep/tests/cylinder_sphere_frame.rs` guards each pose's widest volume
pad at four times its `MEASURED_PAD` entry. The table was written by
spiricarm's PR 6509 fix pass (`795dc76fab`, 2026-11-10). It was
measured in debug at ε 1e-9.

By main `9550b98e39`, several poses had drifted. Release, ε 1e-9, widest
pad over the pose's building runs, against its entry:

| pose | entry | widest pad on main | ratio |
|---|---|---|---|
| 0, centre on the wall | 1.4e-11 | 5.12e-11 | 3.66× |
| 1, centre inside | 6.9e-11 | 1.15e-10 | 1.66× |
| 2, centre outside | 6.6e-12 | 1.21e-11 | 1.83× |
| 3, turned chart | 1.0e-10 | 2.88e-10 | 2.88× |

The ratios are the review's. The pads are this lane's, measured with
check 4 forced to eight parts, which is main's reading.

So pose 0 sat at 0.91× its guard, and any further widening reddened it.
PR 6864's check-4 change widened it by 1.77×, and that PR re-measured
the whole table from its own build.

## Why it matters

A guard that has drifted to within 10% of its trigger is not measuring
what it says it measures. Nobody has said which change moved these
pads, or whether the move is right.

## What a fix could be

Bisect the drift between `795dc76fab` and `9550b98e39`. Decide whether
each move is right, and say in the table's doc which build each entry
was measured on.

## 2026-12-01: the r 0.1 rim pose reads 7.3x its entry (TANG's PR 7987)

On `origin/main` `c3953a7e76`'s sources, debug, alone (identical on the
`tang/circle-locus-arm` branch), `cylinder_sphere_frame::a_ball_across_a_cylinder_wall_r_0_1_across_the_rim`
fails its ε 1e-9 run: A ∪ B, B ∪ A and A ∖ B read pad 8.79e-7 against
`guard=Some(4.8e-7)` (four times `MEASURED_PAD[8]`, 1.2e-7), so the
pinned one-stop list gains three entries beside its B ∖ A `EdgeInFace`.
That is past the 3.7x this row measured. 261 s on main, 241 s on the branch.

## 2026-12-14: the r 0.1 rim row is pinned to this stop alone (SECTARMS' PR 8993)

PR 8993 builds the rim poses' B ∖ A, so the r 0.1 row's only red left at
ε 1e-9 is this one. It is now pinned to it alone
(`cylinder_sphere_frame::a_ball_across_a_cylinder_wall_r_0_1_across_the_rim`,
`pinned_red::row` at 1e-9 only): A ∪ B, B ∪ A and A ∖ B each hold
everything but the guard (`at_its_volume` says `over its pad guard
alone;`), and any other stop is red. The pin goes red the day this row's
fix lands, so take it out with that fix. The r 0.2 row runs unpinned.

On PR 8993's merge with main (`a5b01a29e3`), debug, ε 1e-9, the r 0.1
pose reads pad 8.79e-7 on those three runs, and its six neighbours
(c.x 0.44/0.46, c.z 0.29/0.31, r 0.099/0.101) read 8.69e-7 to 8.98e-7 on
the same three runs, each held but for the guard (4 × `MEASURED_PAD[8]`
= 4.8e-7); their other three runs hold. So the rim pose's entry, not one
pose's knife edge, is what drifted. At 1e-6 all 42 runs hold.

## 2026-12-25: the table is gone (`sect/fitted-spans`)

`MEASURED_PAD` and its four-times guard are deleted, and so is the r 0.1
rim pose's pin, which held only that guard. The volume reader stops once
the asked resolution is met, so where a pad lands below it turns on how
finely the section's edges are stored, and is no property of these poses.
Each run now holds the closed form and tells it from a body one part of the
pair off. Which change moved the pads between `795dc76fab` and `9550b98e39`
is still not known.
