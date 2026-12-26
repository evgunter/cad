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
  reports how far off each may be, and evaluation decides it against ε, by
  a named trilean, naming the relations that nearly repeat (W2). The solver has no `atan2`; a relation on an angle is said by its
  sine and cosine.
- A repeat runs at today's count all the way.

## Done when

The slot and the triangle of PR 11481 build, follow their edits and
refuse as that PR says.

## Notes for whoever builds it

From the solver's build and reviews (PR 11573, `geom_core::homotopy`):

- `System::new` states the equations over unknowns and values. A witness
  is `Start` (the drawing's numbers and the values that they were accepted
  at), and `solve` answers `Found { value, within }` for each unknown, or
  refuses. The length to judge against ε comes from how far `within` lets
  a *point* move, so evaluation works it out at the pieces, and not from
  one number alone: a coordinate is a length, and an angle is not.
- `Solution::loosened_by(unknown)` names the equations behind a loose one:
  that is the list of relations that the ε refusal says.
- `Stopped` tells equations that were found to depend from a cause that is
  unclear. Say the second as unclear, and do not guess at relations.
- `over` holds a whole box of values, for the interval lane, and refuses
  with `TooWide` where the box is too large for one proof. That is no
  verdict on the sketch: split the box. `derivative` serves the dual lane,
  and `derivative_enclosure` the bounded one.
- State an angle between two directions by the cross product as well as
  the dot product. By its cosine alone it is followed very slowly near the
  line (`a-direction-told-by-its-cosine-is-not-followed-close-to-its-line`).
- `Structure::Count` says only that the counts differ. Which numbers are
  loose is the graph's to say
  (`a-profile-states-relations-between-its-own-pieces`), before the solver
  is called.
