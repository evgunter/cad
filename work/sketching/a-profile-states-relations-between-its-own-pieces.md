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
