---
id: main-red-six-ssi-rows-pinned-before-the-fits-last-changes-since-pr-11224
kind: issue
title: main red (slow set): six ssi rows of geom-brep, five of them pinned to the fitted spans' counts before PR 11224's last changes to the fit
status: dispatched
opened: 2026-12-28
priority: P1
cost: M
branch: ssi/fitted-rows
---


## What

Six rows of `geom-brep::all` are red on main `0a429e6f53a` at ε 1e-9, 1e-6 and
1.37e-12 (one passes at 1e-6). They came in with PR 11224 (a fitted section
holds the spans that its miss asks for), which was red in them on its own
branch. Run alone at 1e-9, opt-level 1:

| commit | the six |
|---|---|
| `0395ab8a0e8`, main just before the merge | all pass |
| `ab92ec37495`, the PR's head | all red |
| `2db5e2c2fe7`, the merge | all red |

Read, not run: the PR set these numbers last in `82b918ab16b`. After that it
changed the fit four times (`4cfdc298d88`, `8732346b54b`, `98033a8d441`,
`450444705d3`: the gaps between samples are measured, and the cubic is knotted
at the samples) and did not set them again.

| row | asks at 1e-9 | reads at 1e-9 | at 1e-6 | at 1.37e-12 | looks like |
|---|---|---|---|---|---|
| `m5_pr7_ssi::a_curved_domes_level_loop_certifies_at_every_eps`, d = 1 | 266..294 control points | 261 | 100, asks 111..123 | 815, asks 942..1042 | a pin: fewer points, and it certifies |
| `m5_pr7_ssi::a_curved_domes_oblique_arc_certifies_across_its_inflections` | 184..204 | 84 | 35, asks 43..47 | 255, asks 854..944 | a pin: under half the points, and it certifies |
| `m5_pr7_ssi::a_curved_domes_open_arc_certifies_on_few_knots`, d = 2 (its band is 1e-9 at every ε) | 75..83 | 73 | 73 | 73 | a pin: fewer points, and it certifies |
| `review_m5_pr7b_ssi::deviation2a_the_inflected_walls_fit_deviation_is_measured_without_the_ring` | 5.65e-10 m off | 1.43e-11 | passes | the door returns a triple, asks its step budget's refusal | a pin: the pair stands 40 times closer at 1e-9, and the door answers at the least ε |
| `m5_pr7_ssi::the_uncertified_door_refines_until_limbs_1_and_2_pass` (its band is 1e-9) | 183 | 284 | 284 | 284 | **perhaps a loss**: half as many points again |
| `m5_pr7_ssi::a_sliver_the_march_could_step_through_refuses_as_near_tangent` (its band is 1e-6) | a refusal near tangent | certified | the same | the same | **a better answer, at a cost**: below |

**The sliver is certified now, and rightly.** The first wall that no longer
refuses is the hyperbola with `c = 3e-8` on the plain chart, whose two arms are
3.5e-4 apart at the waist. The door returns two branches with tubes of radius
1.2e-4. Each was read at 40,001 places against the closed form
`w = ±√(c + (x − ½)²/25)`: it stays on its own arm, at most 1.55e-8 off it, and
goes one way. No arm is joined to the other. The row stops at that wall, so
what the later walls (the same waist on the near-degenerate chart, and the
three bending pairs) answer is not known.

**Its cost is not a pin's matter**: the row takes 9 s before the merge and 414 s
after, and it stops earlier now than it did. Where the time goes was not looked
for.

This row's own pin was
(`work/oneround/a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605.md`)
named the pair β = 3, which it no longer reaches; it is on this one now.

## What would close it

- The first four: read that nothing but the count or the deviation moved, and
  set the numbers again, with the docs that state them. The
  deviation of the triple that `deviation2a` now gets at 1.37e-12 is not read yet.
  The level loop stops at `d = 1`, so its `d = 3` is not read either.
- The uncertified door: say why it needs 284 points where 183 did. The gaps now
  halved before the fit are the first place to look.
- The sliver: ask for the two arms where the tube is narrower than the gap
  between them, read what the later walls answer, and find the 400 seconds.
  Read 2026-12-31 at e0e44c742c0: ten stacks of ten are in
  `ssi::refine::sampled_between`, which fits every sample again each round and
  reads the miss at every gap. One curve grows from 4 samples by 10 to 20 a
  round and had 9,439 when the row was stopped after 25 s.

## Confirmed by GREEN lane A (2026-12-30)

Bisected locally over main's merges from the 12-28 nightly, the five pinned rows
(the level loop, the oblique arc, the open arc, the uncertified door and
`deviation2a`) turn at `2db5e2c2fe7` and pass at `9c814fdcf6d`. Their pins, set in
round 15 on a duplicate SECT row, now cite this row. The sliver's hyperbola stop is
pinned here already. The two step-import rows that turned at the same merge are on
`work/sect/two-step-import-read-backs-turned-at-pr-11224.md`.
