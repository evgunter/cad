---
id: a-fate-cut-closing-a-circular-edge-on-a-curved-face-faults
kind: issue
title: A boolean of a ball and a brick can end in the fault 'a fate cut closes a circular edge on a curved face'
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found by BOXES' `boxes/one-chart-window` lane (PR 10081), comparing
boolean outcomes on two trees: union, subtraction and intersection over
600 random poses of sphere, spindle and brick bodies.

Two of the 1,800 outcomes end in the internal fault whose words are "a
fate cut closes a circular edge on a curved face"
(`crates/topo/src/boolean/fate.rs`, `CircleOnCurved`). They are the same
two on main `d4e8ac6692` and on the PR, and neither has a spindle. So the
operands are among balls and bricks, and valid.

- **Not kept:** the two poses. The harness was not committed, so the first
  step is to find such a pose again.
- **What is wanted:** the cut built, or a typed refusal of what is not
  built. A fault says that the kernel broke, which this input did not show.
