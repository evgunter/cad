---
id: a-blends-validity-is-read-over-its-growth
kind: issue
title: Whether a blend of an edge exists is read as its size grows from zero, for any two analytic supports
status: closed
closed: 2026-12-28
pr: 10456
opened: 2026-12-24
priority: P0
cost: H
parent: a-fillet-along-two-crossing-cylinders-refuses
branch: canal/growth
---


A blend is the one that its edge grows into (Ev, PR 10289;
`crates/sweep/README.md`, "What a blend means"). Predicates 1 and 3 and the
ball's existence read closed forms of that today, one per arm.

For an edge between two analytic supports, and a ball or a chamfer:

- **over the growth**, from zero to the length asked for: each support's
  offset is regular, and the two cross at an angle clear of zero, so that
  the edge is carried to one path, once round;
- **at the final length**: the chord between the two contacts is definite,
  and the band does not fold, read over the arc and not over the circle.

Each is an enclosure over (station, length), a margined length, and a
typed refusal that says which failed and where. A chamfer reads the same
against the edge's own curvature. An edge ending at a node, a knife edge
and a spline support refuse as not built.

## Done when

Both witnesses pass. On a hole of radius 3 in a shaft of radius 10 (mm):
3.4 refuses for the fold (which begins near 3.03) and 4.0 refuses because
the ball does not fit, at 3.5, though every reading at 4.0 alone passes.
The same for a hole of radius 8.5 with a ball of 1, at 0.75. On the arms
that exist it agrees with their closed forms.

## Closed

PR 10456.
