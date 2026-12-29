---
id: a-corner-that-two-parts-of-a-cuts-tool-share-is-named-for-one-of-them
kind: issue
title: A corner that two parts of a cut's tool share is named for one of them where the cut unites them itself, and for both where they cut in turn
status: open
opened: 2026-12-29
priority: P2
cost: M
---


Found on `atrest/seats-that-share-a-rim`, and run at `f64`, ε 1e-9.

**The scene.** Two blocks 0.5 high stand side by side and touch at x = 2, each
with the two corners there cut off by a flat bevel of 0.25: outlines (0, 0),
(1.75, 0), (2, 0.25), (2, 2.75), (1.75, 3), (0, 3), and (2.25, 0), (4, 0), (4, 3),
(2.25, 3), (2, 2.75), (2, 0.25). They are cut from a block that holds them, but
for a slab at the top. Four corners of the pocket, at x = 2, are a corner of
each.

| the cut | those four corners |
|---|---|
| the two listed, in either order | `Merged` of the two |
| the two as one `Assemble`, in either order | the corner of one of the two |

Main builds the same cut with the same volume (126.0625). Its names were not
read: this branch changes nothing under `crates/editor-core/src`, and main fuses
this tool as well. With a plate under the two, and with rounds in place of
the bevels (which main refuses), the names are the same.

With rounds and the plate, two edges follow from it: an arc of the first part
that ends at such a corner on the pocket's ceiling carries a `Fragment` of its
two ends, though it is whole, since the corner has the other part's name. In turn
it has none. Every other name of the 136 is the same but for the `Assemble`'s own
layer, face and edge and corner.

It is the corner's side of
`work/borders/an-edge-a-cut-joins-from-two-of-its-tools-parts-is-named-for-one-of-them.md`,
which has the cause for edges: the fold's step joins the two and the naming is
told of the kept key alone.

## Done

When the corner is `Merged` of the two in every order, and the *Not yet* in
`three_parts_at_rest_cut_as_one_as_they_do_in_turn`
(`crates/editor-core/tests/parts_whose_rims_meet_rest_quietly.rs`) comes out,
with its vertices compared as its edges are.
