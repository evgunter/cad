---
id: the-two-edge-frame-concedes-an-unstated-sliver-past-its-second-rim
kind: issue
title: A corner's two-edge frame concedes an unstated sliver past its second rim, and does not say where that crossing is conceded
status: open
opened: 2026-12-20
priority: P2
cost: M
---


## Finding (2026-12-20)

This was raised by the moving-corner design fork, rounds 5–6. Three designers traced it independently. The record is on `analysis/design-fork/embed-moving-corner`, in `analysis/design-fork/moving-corner/{A,B,C}-report-r5.md` and `-r6.md`.

`two_edges` (`crates/topo/src/clearance/injective.rs` ≈8126–8152) builds a corner's frame at `o`, which is `segment(e1)`'s carrier end at the vertex. Its axes are `to1 = far1 − o` and `to2 = far2 − o`.
- `e1` is exact on its side: `o` and `far1` both lie on its carrier.
- `e2` is not. Its own line starts at its carrier end `v2`, not at `o`, so the frame's second rim is the chord `o → far2`.
- The face's part of the cell can lie past that chord by a sliver. The sliver is at most |v2 − o| wide (two end residuals) at the vertex and tapers to zero at `far2`.

Every hold claim reads the face's part as the corner's sector spanned by those chords:
- `corner` (≈8207 on);
- `pieces`' quadrant "superset" bullet (≈8355 on);
- `cone` (≈8445 on);
- `present_plane`'s `whole` arm (≈8700–8790).

None of them states the sliver. The code's comment calls `o` "the vertex".

## What is owed

1. State the sliver at `two_edges` and at each hold claim, with its bound: the end residual of the edge the frame does not start from, largest at the vertex.
2. Say where the crossing it carries is conceded (designer C, round 6). Showing that the presentation holds the face up to the sliver is not enough: a poke-out is face the presentation does not present, lying within the residual of the vertex on either side of the separator. One of these must be stated:
   - (a) the sliver lies on the face's side because the departure's first-order sign already holds there, beyond a stated distance from the vertex; or
   - (b) the sliver is conceded inside the one order-zero distance as a recorded value, not as a band pass. Composing two band passes is what `[topology.tiers]`' order-zero means does not do.
3. Pin it with a row. A poke past a rim at the vertex end, within the residual, is held. A residual-wide poke at mid-rim is not held (designer B, round 6).

The moving-corner build presents a vertex-alone corner at the stored vertex `P_F(v)`. There both rims are chords, each conceding its own edge's end residual. That build cites this row for item 2 and does not settle it alone. The sliver predates the fork, and S3 does not widen it.
