---
id: a-sketch-has-no-constraint-solver
kind: issue
title: A sketch has no constraint solver: evaluation solves a profile's sketched numbers from its drawing, or refuses where the way stops
status: parked
opened: 2026-12-23
priority: P1
cost: H
blocked_on: [a-profile-states-relations-between-its-own-pieces, a-rough-profile-gives-its-pieces-without-judging-its-joints, equations-are-solved-along-a-path-from-a-witness-with-a-proof]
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
- A repeat runs at today's count all the way.
- It says what a value means that the profile reads and its drawing does
  not hold (`Doc::drawing`, `Doc::read_by_profile`). Each act writes every
  value that there is, so one is missing in these ways:
  - it had none at the last act: another profile's number that was loose
    then, or what is worked out from one; a variable whose definition
    refused; an index, or what reads one, which has a value for each
    member;
  - an edit since then brought it: of the profile's steps, of what it is
    drawn on, of a definition or an operation above it, or the hold of
    another profile's loose number;
  - an edit since then dropped it from the drawing and a later one brought
    it back: it was worked out from the profile's own number for a while.
- `Sketch` is given the solved numbers with the values. Today it writes
  the values as they stand and leaves the other numbers where they were
  drawn, which is where they are while a hold is all that fixes one. Once
  they are solved, those two are of different figures, and the way would
  start from one that nobody saw. `DefineVar` on a sketched number, which
  writes the values too, has the same need.

## Done when

The slot and the triangle of PR 11481 build, follow their edits and
refuse as that PR says.
