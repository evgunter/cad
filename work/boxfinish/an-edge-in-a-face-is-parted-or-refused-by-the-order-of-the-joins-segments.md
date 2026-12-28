---
id: an-edge-in-a-face-is-parted-or-refused-by-the-order-of-the-joins-segments
kind: issue
title: An edge lying in a face is parted or refused EdgeInFace by the order of the join's segments, so a Boolean's other way round can refuse
status: closed
opened: 2026-12-26
closed: 2026-12-27
pr: 11874
priority: P0
cost: M
---

**Found** by the review of PR 11263, and traced to the order on main by its
author. `ring_hunt` is the review's generator, on
`review/ring-goes-with-its-partner`. `f64`, default ε.

**The pose** (`ring_hunt holes 139`, without its turn of 0.3 about `z`):

    // Prisms along z: (corners, bulge of the first side), z.
    let a = ([(0., 1.), (4., 1.), (4., 5.), (0., 5.)], 0.0, (0.0, 1.0));
    let a_less = ([(2., 3.25), (2.25, 3.5), (2., 3.75), (1.75, 3.5)], -0.1, (-2.0, 5.0));
    let b = ([(1., 0.), (4., 0.), (4., 3.), (1., 3.)], 0.0, (0.5, 1.5));
    let b_less = ([(1.5, 1.), (2.5, 1.), (1.5, 2.)], -0.1, (-2.0, 5.0));
    // (a - a_less) meets (b - b_less), either way round.

The hole through `b` has a side on the line of a side of `a`, so an edge of
the one lies in a face of the other.

**How often**: with PRs 11156, 11167 and 11263, about one `holes` document in 110
that main builds in full loses an operation to this. Over seeds 5000 to 5900,
13,802 operations, that is 8, beside 98 that main refuses and they build; and
of 12,308 of `tilt`, 1 beside none. (The same review's re-read. Witnesses:
`holes` 5015, `b ∩ a`, `Shared`, and `tilt` 5158, slab ∖ lump, `Unplaced`; both
build in some drawn order.)

**The order alone decides.** On main at 0b99715ad7, with the join's list armed
in other orders (`topo::join_segments_in_order`, PR 11156's hook, planted
there): `a ∩ b` refuses `EdgeInFace { gap: Shared }` in the list's own order and
builds in others; `b ∩ a` builds. With PRs 11156, 11167 and 11263 the list's
own order is another, and it is `b ∩ a` that refuses.

| document | operation | gap | main, own order | main, drawn orders | the three PRs, own order |
|---|---|---|---|---|---|
| `holes` 139 | `a ∩ b` | `Shared` | refuses | some build | builds |
| `holes` 139 | `b ∩ a` | `Shared` | builds | | refuses |
| `holes` 210 | `b ∩ a` | `Shared` | builds | some refuse | refuses |
| `holes` 759 | `a ∩ b` | `Shared` | builds | some refuse | builds |
| `holes` 759 | `b ∩ a` | `Shared` | builds | | refuses |
| `tilt` 1067 | slab ∖ lump, the second slab | `Unplaced` | builds | some refuse | refuses |

Every body built is one body, by its faces and its volume.

**Not read yet**: what the order leaves different for `slit::part_riders` to
read. `Shared` is an end that lies on the face's loops more than once, or a
face pair that coincides
(`parting/the-boolean-parting-refuses-its-rarer-configurations`).

**Done when** each of these gives one body in every order drawn.

## A plain document refuses in every order, so P0 (2026-12-27)

A square of side 4 and height 1, its corner at the origin, and a wider plate around
it, from (-1, -1) to (5, 5) and as high, less two upright triangular holes that
each touch the square's side at one corner:

- (1, 0), (1.5, 1), (0.5, 1)
- (2.5, 0), (3, 1), (2, 1)

On main at 2679730657, with the two holes as one tool, over the three corners that
their sketches can start at and either order of the two in the tool:

- the wide plate less the tool, met with the square in that order, refused
  `EdgeInFace { Shared }` in **all 12 turns of its join** with one order of the
  holes, and in none with the other;
- the square met with that plate refused in 0 to 9 of 12;
- the square less the tool refused in 3 or in 9 of 12.

## What it was, and the cure (2026-12-27)

Two faults in `slit::part_riders`, neither about where an end lies on the
face's loops, as this row had guessed.

**`Shared`: a record that named the wrong half of a face.** Two edges lie in one
face. The first parting divides it, and one half keeps its key. The second
edge's record still named the key, and where that was the half without the edge,
both halves were handed over: the one by the record, the other because it holds
the edge. The join's order decides which half keeps the key. Shown on each of the
documents above, `holes` 5015 both ways round, and the plate of `corners/171`: the
half that keeps the key never holds the edge's middle, and the other always does.
The records are carried over each parting now, before the next edge is read
(`over_parting`), where one pass did it once all were made.

**`Unplaced`: a boundary edge with a record of its own.** In `tilt` 1067 and 5158
an edge's end rests inside an edge of the face's boundary, which so has to be
divided there, and that edge lies in another face. `rest_on_boundary` placed only
the records of vertices resting on it, and refused this one. It reads it on the
two pieces now, by the function that reads a divided face's records
(`read_on_pieces`). It built in the orders that part the boundary edge first.

Rows: `crates/sweep/tests/an_edges_record_follows_a_parted_face.rs`.
