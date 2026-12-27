---
id: a-marchs-state-has-two-units-for-its-step-and-its-turn
kind: issue
title: A march steps, turns and settles in its chart's units, and a stretched chart refuses grazes for it
status: open
opened: 2026-12-27
priority: P1
cost: H
---

A march's state is a chart's coordinates, and `crates/geom-brep/src/ssi/march.rs`
measures it in the chart's own units: the settle's correction is the shortest in
them, and the tangent's turn (`dot(&d1, &prev)`), the null direction and the state's
rungs read them too. A stretched chart weighs one direction against another. Beside a
touch that multiplies the ratio of the curvatures that the settle zigzags by, and the
settle spends its count.

**What it costs.** Of 432 rods grazing strips stretched 3, 10, 30 and 100 times, at ε 1e-9,
286 give their one loop. With the settle's correction taken the shortest in metres
318 do: 46 that nothing else answers, and 14 that it loses. (The review of PR 11815,
`review/settle-idle-rule/report.md` at `519407401c`, M1 to M3, m1, m8, S5, S6.)

**The settle alone in metres is worse than none of it.** PR 11815 tried it and took
it out. The settle then stepped in metres while the turn was read in chart units. At
the sharp end of a thin loop the march went from one side to the other and back for
its whole budget, seed after seed: 1,256 s where main refuses in 4 s. It also gave
the sections of
`a-thin-loops-sharp-end-gives-the-section-a-second-closed-branch` a second branch,
and refused a body that main builds.

## What it asks

One metric for the state, in every reading of it:

- the step, the tangent's turn, the null direction, and the state's rungs;
- `settle_crossing`'s own correction (`pair.rs`), least in chart units;
- a chart whose directions are not orthogonal: weighing each coordinate by its own
  length leaves out the angle between them, and on a wall sheared by `k` the
  correction is up to `√(1 + k²)` times the shortest;
- near a pole, where a coordinate's length goes to zero and its correction is
  multiplied without bound.

It follows the second branch's row, whose cause decides how a thin loop's end is
marched.
