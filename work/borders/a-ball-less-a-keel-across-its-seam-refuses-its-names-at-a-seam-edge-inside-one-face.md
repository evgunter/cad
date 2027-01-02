---
id: a-ball-less-a-keel-across-its-seam-refuses-its-names-at-a-seam-edge-inside-one-face
kind: issue
title: A ball less a keel whose rim crosses the ball's seam builds in the kernel and refuses its names: a seam edge lies inside one face, on both its sides
status: open
opened: 2026-12-26
priority: P1
cost: M
---


Found by the review of PR 11386, and measured again on that branch
(`parting/rim-on-a-seam`, main `9826a08bc9` merged in), default ε.

## Witness

An editor-core document: the ball of radius `√2` about the origin, a bulge-1
semicircle revolved a full turn about `y`; the keel, the triangle
`(√2·sin .4, √2·cos .4), (.45, 1.15), (.7, 1.05)` revolved a full turn about
`y`, placed against the ball by a turn about the origin; and
`Subtract { from: ball, tool: keel }`. The triangle's first corner sweeps a
circle on the sphere, and both its cones go into the ball.

| Keel turned | Kernel's result | Naming |
|---|---|---|
| about `z` by 0, 0.3, −0.5, −1, −1.5, −2, −2.5; about `x` by −0.3, 0.2, 0.3 | builds | `UnsupportedSeamSides { shape: NotTwoFaces }` |
| about `z` by 1, 2; about `x` by 1.2 | builds | `Emission`: "a copy of a corner held as several meets no recorded discard between them" |

So no pose that was asked gives a document its body. In the second row the
rim is clear of the ball's seam, and the refusal is that of
`work/heldrecords/a-v-ring-keel-on-a-blocks-face-refuses-naming-its-corner-copies.md`.
This row is the first one. The kernel's result passes tier 3′ at 0.3 about
`x` and at −1 and −2 about `z`
(`crates/sweep/tests/a_closed_rider_lying_in_a_face.rs`).

## Where

`chord_kind` in `crates/editor-core/src/names/emit_topo.rs` takes a seam edge
to lie between two faces, and refuses one that has one face on both its
sides. Not traced: which edge it is, and whether it should be in the result
at all. The witness of
`work/borders/a-ring-through-a-cylinders-wall-unites-and-then-refuses-its-names.md`
was a seam that nothing needed there; settle that first here too.

Not measured: what main named at −1 and −2 about `z`, where before PR 11386
the kernel left the rim one edge and tier 3′ refused the result.

## Done when

The first row's poses give a document their body, and its names survive a
change of the keel's turn.
