---
id: a-marchs-state-has-two-units-for-its-step-and-its-turn
kind: issue
title: A march steps, turns and settles in its chart's units, and a stretched chart refuses grazes for it
status: open
opened: 2026-12-27
priority: P3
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

## Measured again on 2027-01-02, and re-banded P3

**Main answers most of these poses now.** On `7be8f2974de`, of 1,152 rods grazing
stretched strips and walls, along their long way and across it, 725 give their
loop: 452 of 576 at ε 1e-9 and 273 of 576 at 1e-6, and none gives a wrong branch.
Of the strips at 1e-9 it is 278 of 288. What changed since the count above was not
bisected.

**A march in one metric answers no more of them.** A prototype took the state's
correction, tangent and turn in metres, by choosing in each correction the multiple
of the locus's tangent that leaves the point's motion in space square to the curve.
No answer of it was wrong.

| | Main | The settle alone | All of it |
|---|---|---|---|
| ε 1e-9, of 576 | 452 | 444 (loses 14, gains 6) | 441 (loses 17, gains 6) |
| ε 1e-6, of 576 | 273 | 278 (gains 5) | 285 (loses 5, gains 17) |

**Why it loses.** Two of its losses were traced, both on a strip stretched 100
times. The correction that is shortest in space runs from a seed well past the loop
to the loop's tip, where the two surfaces are nearly tangent. The one that is
shortest in the chart lands on the loop's side.

- 100 ε deep, none of four seeds settles, where main's given seed settles on the
  side and its march closes in 72 steps.
- 30 ε deep, the seed settles just past the tip, with a residual of 1.9e-11 m and
  1.3e-7 m off the curve. The march goes round for its 20,000 steps and never meets
  it.

A march in one metric would have to mend that first: seed the loop's side, or
refuse a seed that settles at a tip.

**`settle_crossing`'s correction is no reason.** Its system is three equations in
three unknowns, of full rank where the crossing is transversal, so its solution does
not depend on a metric there.

**What would still be a reason:** a body that is refused for it, a march that runs
near a pole, or a chart sheared far enough to matter. None was met here. Whether any
march reaches a pole was not checked.
