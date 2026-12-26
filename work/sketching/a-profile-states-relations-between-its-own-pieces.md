---
id: a-profile-states-relations-between-its-own-pieces
kind: unit
title: A profile states relations between measures of its own pieces, and says from their graph alone what is loose or said twice
status: parked
opened: 2026-12-26
priority: P1
cost: H
blocked_on: [a-number-drawn-in-a-profile-is-kept-apart-from-one-that-was-meant, a-profile-point-reads-an-earlier-pieces-centre-or-vertex, a-profile-director-holds-one-direction2-and-reads-a-straight-pieces-heading]
---

DESIGN `[sketches.drawn]` and `[sketches.fixed]`; W9.

## What

- A relation is an equation between measures of the profile's own points,
  directions, lines and arcs: distance (signed from a line), angle
  (directed), length, radius. Each side is a formula over measures and
  variables. A measure that has a sign or a direction is read with it.
- "Parallel", "equal", "tangent" and the rest are names for that one form.
- It reads any piece by its step and role, earlier or later, by the reads
  that SELFREF builds. In a repeated step it holds for each copy.
- What a step already checks (`Start` arriving tangent, an end that must
  lie on a bound ray) is one of the equations where its numbers are
  sketched, and nobody writes it again.
- From the graph of relations and sketched numbers alone, with no floats:
  the numbers left loose, or the whole set that says too much.

## Done when

A profile stores relations, and evaluation refuses one that is loose or
over-stated, naming the numbers or the set. One that is neither still
refuses as unsolved, until `a-sketch-has-no-constraint-solver` lands.

## Notes for whoever builds it

- In the corpus of real sketches (`sketching/sketch-corpus` at
  `278b900f5bd`, `analysis/sketch-corpus/REPORT.md`), 57% and 66% of those
  analysed relate two things without saying how much (equal, parallel,
  tangent), so relations with no value of their own are the usual case.
- Loose or over-stated is a question of the graph (the whole dependent
  set, and not the last relation added). Relations that depend only at
  today's numbers are the solver's to find.
- An angle is stated so that it can be solved near 0 and 180°: see
  `a-direction-told-by-its-cosine-is-not-followed-close-to-its-line`.
