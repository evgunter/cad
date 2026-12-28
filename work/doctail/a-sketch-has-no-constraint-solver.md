---
id: a-sketch-has-no-constraint-solver
kind: issue
title: A sketch has no constraint solver: the witness contract (W1 to W9) is ruled and only the document's side of it is built
status: open
opened: 2026-12-23
priority: P2
cost: X
points: 40
refs: [S40, the-witness-edits-need-a-facade-type]
---

## What

The contract is `crates/editor-core/README.md:64` and the clauses after
it. The datum, its doors and its refusal types exist. Three parts do
not:

- the solve and its certificate (W2, W3): no evaluation constructs
  `WitnessBifurcation`, and no predicate is named
  `solver_branch_margin`;
- the check of `ReWitnessBulk`'s certificate (W4): the doc of
  `crates/editor-core/src/edit.rs:516` says that the shape alone is
  validated, so a false certificate is accepted;
- the structural layer over the constraint graph (W9).

`work/refs/S40.md` holds the two reserved names that wait for it.

Nobody is known to need it yet, which is why this ranks below P1:
profiles are drawn with stated coordinates and variables, and no
producer writes a witness for `ReWitnessBulk` to adopt.

## Done when

A sketch written as constraints evaluates to a certified assignment or
refuses `WitnessBifurcation`, and `apply` refuses a `ReWitnessBulk`
whose certificate does not prove its claim.
