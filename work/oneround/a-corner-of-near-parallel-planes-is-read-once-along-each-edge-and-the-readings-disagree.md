---
id: a-corner-of-near-parallel-planes-is-read-once-along-each-edge-and-the-readings-disagree
kind: issue
title: A bent wall moved alone is refused: its corner is read once along each edge, and between near-parallel planes the readings part
status: closed
branch: oneround/one-face-corner
opened: 2026-12-27
priority: P1
cost: M
closed: 2026-12-27
---

`replace_face_offset` (`crates/topo/src/replace_face.rs`, `solve_corners`)
finds a moved corner once along each edge that ends there, and holds the
places to each other. Where two walls at the corner are near parallel, a place
is off by a roundoff over their sine, or by the wall's stand-off from its
corners over it, so the places part and the move is refused as
`VertexDisagreement`.

**Measured** on a prism whose one side is bent by 40 to 1e6 bands over its
length, one wall of the bend moved alone, 1 and 100 m, turned and square to the
axes, main at `63f2a17db78`:

| ε | built, walls stored on their corners | built, one wall stored 0.45ε off |
|---|---|---|
| 1e-9 | 102 of 192 | 0 |
| 1e-6 | 120 of 168 | 0 |
| least | 0 of 192 | 0 |

At 1 m, square to the axes, 40 bands and the least ε, the places stand 1.31e-7 m
apart against a zero of 1.37e-12 m. Every body that was built passes tier 3
with the ridge in place, so what is wrong is a refusal. **A box is not
touched by this:** each face of a box moved by 0.1 m builds in 48 of 48 at the
least ε, turned or not.

**The cure.** Where every wall at the corner is a plane the corner has one
place: it is moved from where it stands by what each wall is asked to move,
and an edge there runs on its two planes' own line where that passes both its
corners to ε, and between the corners where it does not. A corner that a curved
wall meets keeps the readings along its edges.
