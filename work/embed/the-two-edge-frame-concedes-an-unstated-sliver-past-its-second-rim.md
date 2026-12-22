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

## Stated, and what stays open (2026-12-21)

The moving-corner build (`embed/moving-corner-anchored`) states the sliver once, among the module's ε concessions (`crates/topo/src/injective.rs`, "The sliver past a corner's unspelled rim"); `two_edges` and each hold claim point to it. Where its crossing is conceded is (a): past `s = (|ψ(c)| + r)/sin α` from the vertex the corner's first-order sign holds over the wedge. Within that distance a wedge point may lie past the separator by up to `|ψ(c)| + r`. The count of residuals in that depth depends on the spelling:
- spelled from one edge's end, `r ≤ pin1 + pin2`, so the worst point is past the separator by three residuals (the corner's offset and the two end pins), each decided at the band;
- spelled at the stored vertex, two (the corner's offset and one pin per rim);
- on the `e1` fallback, where tier 3 lacks either pin, tier 3 does not bound `r` at all.

Where the other rim stands near a right angle to the spelled one, the wedge can also fall outside the quadrant the corner is presented as, so face points in it are dropped rather than read past a separator; the module's concessions say so beside the sliver. A poke at the vertex end within the residual is pinned as held (`the_read_is_reached_through_the_presentation`). A residual-wide poke at mid-rim has no fixture: each rim is a chord to its own edge's far end, so a line edge's miss tapers to nothing there.

Open:
- Whether a vertex's concession should be held to one band, by (b) (the rim's `r` added to the corner's recorded sum, which at a point scalar is a pass at the band and so would undecide one-fact reads that settle today) or by another means.
- The value read of a corner carries the same sliver.
