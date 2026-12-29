---
id: an-edge-that-ends-on-a-torus-twice-and-crosses-it-between-refuses
kind: issue
title: Two equal donuts that overlap side by side refuse every op: an edge cut to end on the other's skin at both ends and crossing it once more between is refused
status: open
opened: 2026-12-26
priority: P0
cost: M
---

## What a user meets

Two donuts of one size that overlap side by side do not unite, intersect or
subtract:

> CurvedPierceUnsupported { trim: None }

Nothing about the place is special. Found by CPAIR's sweep of donuts against
other solids (PR 11526).

## Measured

On main `d37af72d83e`, `f64`, ε 1e-9. The first donut has
`R` 1.5 and `r` 0.5 about `y`, at the origin. Union in both orders and the
intersection were run in each place, and the three end alike.

| the second donut | moved by | answer |
|---|---|---|
| the same | (0, 0.1, 1.1) | refuses |
| the same, turned 0.7 rad about its axis | (0.3, 0.1, 1.1) | refuses |
| the same, its axis tilted 0.3 rad about `x` | (0.23, 0.07, 1.3) | refuses |
| the same | (0, 0, 1.1), (0, 0, 1.0) | refuses |
| `R` 1.1, `r` 0.35 | (0.23, 0.07, 1.3) | builds: 9.193462638 and 0.868599048 m³, which add up |

In these both profile arcs meet 45° off the tube's top (the last row's second
donut at the top), so that no edge touches the other skin. Drawn from two arcs
that meet at the top and bottom, the same donut refuses too, 0.9, 1.0 and 1.1
aside at one height, but at an edge's touch: see below.

## Why

Traced on `d37af72d83e` with a print at the raise. In the first pose the edge is
the donut's own circle of radius 1.146 at `y = 0.354`, which crosses the other
skin four times. The sweep has cut it at two of them, from (1.007, 0.354, −0.547)
to (−0.959, 0.354, 0.628), and the piece crosses once more between, near
(−1.007, 0.354, −0.547).

So both its ends are on the surface and a crossing is inside. That is
`curved_face_arm`'s `(Zero, Zero)` arm (`crates/topo/src/boolean/reduce.rs`). It
takes a crossing that stands on the face's boundary (`SpanVerdict::Pierce` with
`at` not `StandsOn::In`), and a piece with none; every other answer falls to
`_ => Err(frontier())`, where this one is raised. That the answer there is a
`Pierce` inside the face is read from the geometry, and was not printed.

## What a fix owes

Likely the split that the arm already makes at a boundary crossing, made at one
inside the face as the arm with two ends on opposite sides makes it. The two
ends have to keep their own records on the face. A circle can cross a torus four
times, so any circular edge can meet this, a rod's rim among them.

## What stands behind it

Two donuts of one height laid flat (the fourth line of the table) also touch
at their tops and bottoms, where their crown circles cross, and their section
crosses itself there. That is
`work/ssi/no-march-ends-at-a-toruss-crossing-tangency.md`, not reached yet.
Where an edge or a seam runs through such a place, the pierce refuses at the
edge's own touch first: `CurvedPierceUnsupported` at the crown circle, or, 1.0
aside in `x` with both seams at the touch, `CurvedPierceEscalated { decision:
ArcTorusRoots }` at `CircleTorusRead::SubSide`, margin 1.966e-9. The touch is
`work/borders/a-pipes-seam-that-grazes-an-off-axis-pins-side-refuses.md`.

**Closes when** the table's poses that stand at two heights build in every op
and both orders, at volumes that add up.
