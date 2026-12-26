---
id: a-sketch-has-no-constraint-solver
kind: issue
title: A sketch has no constraint solver: evaluation solves a profile's sketched numbers from its drawing, or refuses where the way stops
status: parked
opened: 2026-12-23
priority: P1
cost: H
blocked_on: [a-number-drawn-in-a-profile-is-kept-apart-from-one-that-was-meant, a-profile-states-relations-between-its-own-pieces, a-rough-profile-gives-its-pieces-without-judging-its-joints, equations-are-solved-along-a-path-from-a-witness-with-a-proof]
---

Moved from DOCTAIL on 2026-12-26 with its id, re-cut to Ev's answer on
PR 11481, and re-banded: Ev asked for sketching, so it is needed.

DESIGN `[sketches]`; W1 to W9. This joins the four rows it waits on.

## What

- Evaluation solves a profile's sketched numbers from its drawing, and
  the steps then replay and validate as today.
- It works at every lane: at `f64`, at an interval, at a dual, and with
  solved numbers as opaque symbols in the symbolic one.
- It refuses by name: loose numbers, a set that says too much, relations
  that depend on one another here, and a way that stops, with the value
  reached and the value asked. Another solution is offered only where one
  is found and proved, and taking it redraws.
- It lists each choice that only the drawing made.
- It uses a solved number only where that is known well enough: the solver
  reports how far off each may be, and evaluation decides it (asked of Ev in
  PR 11601: against ε, by a named trilean, naming the relations that nearly
  repeat). The solver has no `atan2`; a relation on an angle is said by its
  sine and cosine.
- A repeat runs at today's count all the way.

## Done when

The slot and the triangle of PR 11481 build, follow their edits and
refuse as that PR says.
