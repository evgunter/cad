---
id: mates-that-need-a-numerical-solve-refuse
kind: issue
title: Mates that no constructive fold solves refuse: numerical solving under the witness contract is not designed
status: open
opened: 2026-12-23
priority: P2
cost: X
design: true
points: 40
refs: [a-sketch-has-no-constraint-solver]
---

## What

`crates/editor-core/ASSEMBLY.md:29` (A1, rung c) and W8
(`crates/editor-core/README.md:118`) promise mates solved numerically,
with a point of ∏SE(3) held as the witness. `src/mate/` places instances
by a constructive fold with no witness, so a set of mates that the fold
cannot take one at a time refuses (A11). How a mate node stores its
witness, and in which chart its box is read, has not been designed.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

The mechanism is ratified in W8, and a closed loop of mates places its
instances or refuses by name.
