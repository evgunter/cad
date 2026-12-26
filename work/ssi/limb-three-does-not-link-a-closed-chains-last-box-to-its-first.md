---
id: limb-three-does-not-link-a-closed-chains-last-box-to-its-first
kind: issue
title: Limb 3 does not link a closed chain's last box to its first; the marched winding presumes they share a point
status: closed
opened: 2026-10-31
priority: P3
cost: C
closed: 2026-12-26
pr: 11476
---


Filed by SECT's `sect-onesix` lane (PR 6153), from its confirmation review.

## Measured

`one_arc_r3` (`crates/geom-brep/src/ssi/one_arc.rs`) checks that the
pieces of consecutive boxes `k − 1` and `k` share a root, for
`k = 1 … n − 1`. It does not link box `n − 1` back to box `0`. For a
closed carrier, `r3_reaches_end` then puts each end piece within ε of
the start point, but nothing proves the two end pieces share a point.

`pair_section::winds` (`crates/geom-brep/src/pair_section/winds.rs`,
module docs, "The premise at the seam") rests on that link. So do its
homotopy from the walk to the carrier, `once_round`'s wrap adjacency
and `gated`'s `(i + n − 1) % n` neighbour. The premise is stated
there, and nothing checks it.

## What closing it takes

For a closed carrier, run the same shared-root test between the last
box and the first in `one_arc_r3`, and refuse `Unlinked` where it
fails. Then measure what it moves: every closed ℝ³ loop is
re-certified through it.

- 2026-11-02 — moved from SSIMARCH to SSIARITH by `git mv` when SSIMARCH merged into SSIARITH, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and SSIMARCH had fallen far under it).

## Closed (PR 11476, 2026-12-26)

Limb 3 now asks the last box and the first for a shared point, but only
under these conditions:

- The carrier's two ends are not read apart (`closes`). That is closed to
  rounding, not proved closed.
- Neither end box is a node's.
- In the chart, the image closes too. An image that runs from side to
  side of its chart is not asked, and neither is one that the caller cuts
  at a seam, whose chains are read one by one.

Elsewhere `winds` still presumes the link:
`winds-presumes-a-seam-link-that-limb-three-may-not-have-made`.

As a function, `one_arc_r3` accepted half a circle's chain for the closed
circle (`half_of_a_closed_circles_chain_is_refused`). No cover that limb 3
lays is known to need the link: such a cover holds the whole carrier.
Nor is a proof written that none does.
