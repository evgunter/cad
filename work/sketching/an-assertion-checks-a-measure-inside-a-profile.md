---
id: an-assertion-checks-a-measure-inside-a-profile
kind: unit
title: An assertion checks a measure inside a profile, and an extra relation that already follows can be kept as one
status: parked
opened: 2026-12-26
priority: P2
cost: M
blocked_on: [a-sketch-has-no-constraint-solver]
---

W9 in `crates/editor-core/README.md`. An assertion reads no 2-D measure
today, so a relation that already follows from the others can only be
refused. P2: the refusal is right without it, and only costs a person a
step.

## What

- `Assert` takes the measures that a relation takes.
- The refusal of an extra relation that holds names the assertion.
- Where a later edit removes what implied it, the refusal for the numbers
  then loose offers it back as a relation.

## Done when

A sketch of a rectangle keeps "the fourth angle is right" as a check.
