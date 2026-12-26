---
id: how-a-person-sketches-by-constraints-and-dimensions
kind: issue
title: design: how a person sketches by constraints and dimensions - what a constrained sketch is in the document, what solves it, and what the GUI shows
status: closed
opened: 2026-12-23
closed: 2026-12-26
pr: 11481
priority: P1
cost: X
points: 20
refs: [a-sketch-has-no-constraint-solver, the-viewer-has-no-sketcher, S40]
---

## What is missing

A profile is authored as PATHS steps, each with its own typed numbers
(`docs/PATHS-DESIGN.md`). That algebra is solver-free by design. In
other CAD tools a person draws roughly, adds relations (parallel,
tangent, equal, coincident) and dimensions, and the tool moves the rest.
Nothing here does that:

- No solver is in the tree (`docs/DESIGN.md` `[open.sketch-solver]`,
  "build or bind").
- The interactive sketcher (dragging, placing dimensions, inferring
  constraints, showing what is over- or under-constrained) is
  `docs/DESIGN.md`'s Band 2, "the largest single item".

## What to decide

1. **What a constrained sketch is in the document.** Its own node that
   lowers to a profile, a layer over PATHS steps whose numbers the
   constraints fix, or a tool that only writes PATHS steps and keeps no
   constraints. This one shapes the rest.
2. **How it meets variables and names.** A solved coordinate's
   dependence on the document's variables, a name for a sketch edge that
   survives a re-solve, and which of several solutions an edit keeps.
3. **Build or bind the solver.** DESIGN's leading answer is ezpz
   upstream of the certified core, its output re-checked by our own
   construction. The licence, scalar types and determinism
   (`[determinism]`) need checking against it.
4. **The diagnosis.** DESIGN already rules two layers that are never
   conflated: structural counting, and Jacobian rank at the witness.
   What each tells a person is open.
5. **What the GUI's first version shows**, and what waits.
6. **What Python writes.**

## Done when

Ev has ruled on it, `docs/DESIGN.md` carries the ruling, and the build
is cut into rows with their own costs.

## Cost

20 points, for the design only: two or three designers over several
rounds (as a hard row, 8), a spike of ezpz and of a hand-written solver
on a handful of real sketches, since question 3 cannot be settled by
reading (8), and the `[ev]` PR with the cut of the build (4). The build
is a program's worth on its own and is not in this number.

## Closed

Ev answered on PR 11481: a sketch is a profile whose drawn numbers are
fixed by relations, the accepted figure is the witness to which solution
is built, and the solver is our own. DESIGN `[sketches]` holds it. The
build is cut into the rows that `work/sketching/plan.md` lists.
