---
id: a-corner-on-a-corner-beside-a-rest-is-refused-in-the-solvers-words
kind: issue
title: A corner picked on a corner beside a rest is refused in the solver's own words
status: closed
opened: 2026-12-26
closed: 2026-12-29
priority: P2
cost: E
pr: 11297
---

## What

A block is rested on a plate, and then its corner is picked on the plate's
corner. A plane and a point repeat an equation and no one mate says both, so
the pair is refused. The placement editor has no reason of its own for the
two kinds (`one_mate::unjoined` answers `None`), and says the door's: "this
node's each of constraints 1, 2 fixes an equation the rest of its bundle
already fixes (the bundle pins its copy). Recourse: delete one of the named
constraints, …". An upright edge and then a corner says the like.

The two do hold together where the corners are at one height, so a person who
picks them is asking for something sensible: the corner, slid in the plane.

## Done when

- The panel says it in its own words, with what to pick instead (two sides,
  or an edge).
