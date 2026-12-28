---
id: a-loft-whose-seam-turns-is-refused-at-the-vertex-where-it-turns
kind: issue
title: A loft whose seam turns from convex to concave is refused at rest at the vertex where it turns
status: open
opened: 2026-12-28
priority: P1
cost: M
---

## Finding

**Main builds these bodies and the at-rest gate refuses them.** They are valid.
A strut between two of a loft's walls is convex below one height and concave
above it. The loft cuts it into two edges at that height, at a vertex `V`, with
the two walls lying flat against each other there (180° apart).

| row of `crates/sweep/tests/a_seam_that_turns_is_two_edges.rs` | refusal at ε 1e-9 |
|---|---|
| `a_slanted_strut_of_a_list_turns` | `Uncertified`, Departure, at an edge the walls share, depth 40 |
| `a_strut_to_a_walls_point_turns_flat_and_refuses_a_fold_and_a_pinch` | the same |
| `a_turn_that_is_not_told_stays_whole_within_the_band_alone` | the pair budget, 65,536 (not traced: its strut is one edge with its class open) |

## The trace of the first

The angle between the walls at the strut, computed from the section points
apart from the kernel, runs through 180° at 0.65575537 of the height, and is
180° to within 5e-6 of a degree at the last cells asked. The walls are 1.14 m and 0.10 m wide
there, so nothing about the body is thin.

Of the pairs of cells of the two walls narrower than 1e-3:

| the shared edges the pair is near | how the two cells read them | certified | not |
|---|---|---|---|
| one piece | a side each | 76 | 0 |
| one piece | one of them `Past`: its cell holds `V`, and with it the other piece | 0 | 310 |
| both pieces, and `V` | a side each, naming both | 0 | 164 |

The other 33 pairs have a cell off the strut.

So **every pair with a cell that holds `V` fails, at every depth, and every pair
of sides on one piece alone passes**, down to 1e-8 of the height from `V`.

Which condition stops them is not traced. What the code says, in
`crates/topo/src/injective.rs`:

- A side that runs on past the shared cell (`Zero::Past`) has a separator listed
  for a circle (`planes_through`), and none for a straight edge between two
  spline walls, which have no carrier either.
- A pair near both pieces has one listed, the plane through a chain of edges on
  one line, and it does not certify these.

Shrinking the cells does not help, since some cell holds `V` at every depth.

## What is owed

A reading of two walls at a vertex where their crease turns. Near `V` the two
stand on opposite sides of a plane through the strut, by almost a straight
angle, and which way the crease turns decides nothing about whether they meet.
The reading must still refuse a **fold**, where they come together at 0°.
