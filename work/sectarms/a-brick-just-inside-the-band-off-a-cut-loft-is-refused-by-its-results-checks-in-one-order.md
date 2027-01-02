---
id: a-brick-just-inside-the-band-off-a-cut-loft-is-refused-by-its-results-checks-in-one-order
kind: issue
title: A brick 0.99 zeros off a cut round loft's face is refused by the result's checks in one order
status: open
opened: 2026-12-27
priority: P2
cost: M
---

## What

The round loft of `crates/sweep/tests/a_brick_through_what_a_cut_took_from_a_loft.rs`,
kept at `x ≤ 0.3`, united with the brick `[(0.3 + d, 1.3), (0.5, 2), (0.5, 1.5)]`,
`d` 0.99 zeros either way. Both orders refuse, at ε 1e-6, 1e-9 and 1.37e-12
alike, and by three names:

| `d` | the loft first | the brick first |
|---|---|---|
| 0.99 | `Join`, by 1.01354 zeros | `ResultInvalid`, not finished: `CurvedSideUnread` and three `FitGap` |
| -0.99 | `Join`, by 1.01354 zeros | `OneRecordUncertified`, `TubeNotOneArc` |

Each is a typed limit and no body is wrong.
`a_brick_just_inside_the_band_off_a_round_lofts_cut_joins_it` holds them.

The first column is the good answer: the curve that the brick's face cuts in the
wall passes 1.01354 zeros from the rim's vertex, which stands 0.99 from the
face, and the refusal carries that number
(`a-brick-just-inside-the-band-off-a-cut-round-loft-ends-in-an-invalid-result`
has the sum). The brick first says nothing of it, and at 0.99 the whole result
is built before its checks refuse it.

## Why it reaches this now

The brick's edge is 0.99 zeros from the rim, and `PiecedArc::pieces_contact`
reads it on the rim. It refused in band there while it read only at the middles
that its halving happened to fall on.

## Not traced

Which edges the three `FitGap` are, and so whether they are the 1.01354 zeros. If
they are, the pose wants the vertex's own distance read in this order too, before
the edge is described. The second is the edge of
`a-brick-near-the-band-off-a-cut-loft-has-an-edge-not-shown-to-be-one-arc`.
