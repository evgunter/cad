---
id: a-row-that-a-fold-step-tied-skips-the-reading-of-the-finished-body
kind: issue
title: Vertices that a fold step tied keep its spelling, so their names follow the member order
status: dispatched
opened: 2026-12-29
priority: P1
cost: M
branch: partorder/vertices-of-the-finished-body
---

**Measured** at ε 1e-9: two equal rods of radius 0.6 that cross square and a block that keeps y > -0.3, as one intersect of
three, the rods' seams at 0 and 45 degrees. Of the six orders four name, and two of these give another table than the
other two. The names that differ are the block's own corners there, (±0.52, -0.3, 0.7) and (±0.52, -0.3, 1.3), which come
in two tied pairs, and those of the edges that end at them:

- in one spelling, the crossing of the seam between the two rods with the block's face;
- in the other, the three seams that meet there, each with its sense.

Of 216 scenes of such rods and a block, 43 give more than one table:

| Block | scenes that differ | before that PR |
|---|---|---|
| keeps y > -0.3 | 8 | none: all their orders refused, or one table was left |
| its face runs through both points where the rods touch (y > 0, z > 1) | 32 | 32 |
| x > 0, x < 0, x > 0.2, both rods at 90 degrees | 3 | 3 |

At 90,90 it is again two pairs of the block's corners. Where the face runs through the points, the points' own names
differ too; that was seen at 45,45 and its cause was not looked for.

## Why

The last pass names each vertex by what meets there in the finished body, whatever the steps met first
(`cite_member_edges`, `crates/editor-core/src/names/emit_union.rs`). It reads a row that names one vertex. A row that a
step *tied* holds several, and keeps the step's spelling. So the name follows whether some step held both vertices at
once.

The PR that filed this cured it for the rows of vertices where only seams meet, by reading each vertex of such a row by
itself. It was left there since the same for every tied row renames ties that are the same in every order today. Rows at
a member's corner are an exception that the pass states.

## Done when

Every row of tied vertices that is at no member corner is read a vertex at a time, and the scenes above give one table in
every order that names.
