---
id: an-edge-that-touches-its-own-solids-wall-is-read-as-crossing-what-stands-on-it
kind: issue
title: An edge that touches its own solid's wall from inside is read as crossing another solid that stands on that wall
status: open
opened: 2026-12-29
priority: P2
cost: M
refs: [a-point-read-from-some-of-its-faces-can-be-called-a-crossing, the-gate-reads-no-side-where-an-edge-touches-another-solids-face]
---

## Finding

`topo::subtract` takes a disc out of a slab so that the hole's rim touches the
slab's wall `x = 0` from inside, at one point. The slab finishes at tier 3′ with
that touch on record. A block is seated on the wall, over the point. The two
solids are sound: they share the wall and nothing more.

With a record of the rim and the block's face, the gate and the census refuse
the pair (`TouchInterference`). `TouchSite::EdgeAtFace` takes the rim's own two
faces for the slab's material at the point, and they say that it runs on into the
block. It ends at the slab's own wall, which stands `leaves·τ²/2` off the rim at
`τ` along it, before the block's face. So the length over which the edge's wedge
is its solid's material goes to zero at the point, and a face that is flat or
bulges outward does not save the reading.

Without that record the gate passes the body.

A round trough over a void is lost the same way: the void's ridge touches the
trough's bottom from below, and a bar in the void has its own ridge there. With a
record of the bar's edge and the trough, a gate that reads no side passes the body
at tier 3′, and this one refuses it.

The slab is pinned as found by `a_wall_between_the_edge_and_the_face_is_left_out`
(`crates/sweep/tests/an_edge_touching_another_solids_face_is_read_for_sides.rs`).

## Repair shape

Where the two do not rest, read the edge's solid from every cell that holds the
point, as a crossing of two edges needs too, by a link that takes round faces and
ties of the first order.

## Why P2

The refusal is loud. No operation was found that writes the record: an assembly
records nothing, a union with the block fuses the two, and unions with a ball or a
rod past the wall refuse before that.
