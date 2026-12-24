---
id: a-loop-whose-edges-run-past-each-others-ends-in-band-refuses-as-crossing
kind: issue
title: a loop whose two edges run past each other's ends within the zero, definitely tilted, refuses as a crossing and does not cross
status: open
opened: 2026-12-24
priority: P3
cost: M
---


**The pose** (`loop_crossing_rows::a_run_past_both_edges_ends_refuses_by_its_corners`):
two jaws of one planar loop. The lower one's top edge ends a thousand
zeros inside the upper one's foot, half a zero under it, and the foot rises
away from it at `1e-4`. Each edge goes on past the other's end. The two
stand half a zero to `0.6` zeros apart over their overlap and touch nowhere,
so the loop is simple. Tier 3 refuses it `LoopCrossesItself`, a definite
fault, where a touch, or an undecided reading, is owed.

**Why.** At the corner where one edge ends inside the other, the arm
(`Arm::meeting`, `crates/topo/src/loop_crossing.rs`) compares the corner's
sector with the other edge's half-disc. The sector's side runs along the
other edge, tilted by `1e-4`, and the tilt is levered at the lengths the
two run for, far past the overlap: it is definite, and the side is read
inside the half-disc. The other edge ends a thousand zeros on, where the
side is still within the zero of it, and nothing reads that.

**It is loud**: the body refuses. Main `240c027af2` refuses it as PR 10373
does. Of 434 loops of this family, over overlaps of 12 to a million zeros
and slopes of `1e-9` to `0.02`, 204 of the 252 jaws refused so, both ways
the foot can tilt.

**Done when** the pose is a touch along the run, or refuses undecided. One
way is to lever the tilt at the length over which the two edges run beside
each other.
