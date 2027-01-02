---
id: an-edge-beside-a-face-that-no-boolean-divided-is-classed-by-whole-corners
kind: issue
title: Beside a face that touches itself and that no boolean has divided, an edge is classed by the face's whole corner at each vertex
status: open
opened: 2027-01-02
priority: P3
cost: M
---

Left over from
[a Boolean at a point where a face touches itself](../boxfinish/a-boolean-at-a-point-where-a-face-touches-itself-refuses-most-operations.md).
A boolean divides a plane's face that its boundary cuts apart at a point
(`crates/topo/src/boolean/cut_apart.rs`), so its result has no such face. Two kinds
of operand can still hold one, both by reading and neither with a document that shows
it:

- a body that no boolean made, as one read from a STEP file;
- a curved face, which `cut_apart` does not divide
  ([row](../borders/a-curved-face-cut-apart-at-a-point-stays-one-face.md), which has
  found no witness either).

There `vtxfac::cone_classes` takes each vertex's corner with its whole span, over
directions that the face does not hold, and an edge can be classed `On`, `Out` or
`In` wrongly. Before the division that was 492 edges of the 3,782 drawn documents.

**Two cures.** Divide such a face where it comes in, as `cut_apart` does a result's:
then no reader meets one. Or end each corner where its face's arc does, which
`Pinches::held` did at bdeab4854c6b3ebfab84e50b057e097cdbc3dc0f (PR 11904, not landed):
it read every class right but beside a horn, where it takes the corners whole. The
first is the better one, since it serves every reader.

**Done when** a document of either kind is classed right, or is shown not to exist.
