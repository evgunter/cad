---
id: a-strayed-pairs-arc-is-charged-whole-at-its-fastest-leg
kind: issue
title: A strayed pair's arc is charged whole at its fastest leg, which refuses pairs that a charge leg by leg answers
status: open
opened: 2026-12-27
priority: P2
cost: E
---

Found by the last review of PR 11050 (its MINOR 1), measured there at `40714eb69b0`.

## What is so

`strayed` (`crates/geom-brep/src/curve_pair/walk.rs`) shows that a polished pair is one
stretch with what its pieces may hold by how far each carrier stands from its chord,
over the arc from the pair to the far end of its piece. Where a crease on that arc
leaves its turn unbounded, the charge is half the arc's length, `r.reach(arc)`: the
parameters it runs over at the greatest speed of any knot span that it touches. An arc
that passes a crease by 1e-10 is so charged for all of it at the next leg's speed, 0.8 mm
for a run of a few zeros in the pose that the review traced.

The charge is sound, and the pair refuses where a smaller one would show it.

## What it costs

A sum over the arc's parts between creases, each at its own leg's speed, is still a
bound. It turned 71 refusals into answers in the review's 16,000 readings (45 of clusters
of short legs, 26 of corners), and none of the 71 was wrong. **Not measured since**: the
two commits after that review hold a polish that runs over a corner to its own leg, and
some of the 71 may answer by that.

**Closes when** the arc is charged leg by leg, with a row of one pose that answers by it,
or the review's draws show that no such refusal is left.
