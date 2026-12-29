---
id: a-rod-united-from-two-halves-ties-the-two-points-where-it-touches-an-equal-rod
kind: issue
title: A rod united from two halves ties the two points where it touches an equal rod, where a rod drawn whole names them
status: open
opened: 2026-12-29
priority: P1
cost: M
---

**Measured** on the branch that closes `two-equal-rods-that-cross-square-refuse-their-intersect-as-a-kernel-bug`, ε 1e-9.
A rod of radius 0.6 along z, united from two half rods whose joints stand at x = ±0.6, is intersected with an equal rod
along y. The walls touch at those two points.

| Turns, degrees (z rod, y rod) | Rod drawn whole | Rod of two halves |
|---|---|---|
| 0,0; 45,0 | each point has a name | each point has a name |
| 0,45 | each point has a name | **one name, tied between the two** |
| 45,45 | tied | tied |

At 0,45 only the z rod has edges through the points. On a rod drawn whole they are two lines of its wall. On the rod of
halves both are the seam between the same two walls, told apart by their ends alone, and a vertex cites an edge by its
line, without its ends (`crates/editor-core/src/names/README.md`, Vertices). So the two crossings have one name.

A selection of one of the two points cannot be made. It is a tie and says so; nothing is wrong in silence.

`two_equal_rods_that_cross_square_name_where_they_touch::a_rod_that_was_cut_or_united_names_where_it_touches` pins the tie.

## The question

What tells the two joints apart has to come from the names of their ends, or from nothing. Does a vertex on one of two
edges of one line cite the edge with its ends, or is the tie the answer? The names of the ends are a piece's qualifier,
and N2 keeps those out of a vertex's name so that a cut made elsewhere on the edge does not rename it.

## Done when

Each point has a name, or the question is answered with the tie.
