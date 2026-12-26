---
id: a-fate-cuts-end-lies-in-no-corner-under-some-orders-of-a-joins-segments
kind: issue
title: A fate cut's end lies in no corner of the dropped face under some orders of a join's segments, so a union of a slab and a lump refuses
status: open
opened: 2026-12-25
priority: P1
cost: M
---

**Found** in the review of PR 11156 (`wlong/1400` of its generator, `review/join-order`), on PR 11167's head 3877f5d207 against main at 838908d89d. **Slab ∪ lump**, `f64`, default ε, refuses `ClassificationInvariant`, "a fate cut's end lies in no corner of the
dropped face" (`Limit::NoCorner`, `crates/topo/src/boolean/fate.rs`). Main builds it.

**The document.** The slab is `y` in [-1, 5], `z` in [-0.5, 1], `x` in [-1, 5], and a wedge the triangle from the line `y = 2, z = 1` to the points at angle `a` and distance `q₁`, and `b` and `q₂`, over a range of `x`; the last column is the corner that its profile starts at. The wedges are united in turn.

| a | b | q₁ | q₂ | x | from |
|---|---|---|---|---|---|
| 90° | 135° | 0.75006 | 0.44353 | 1.25 to 2 | 1 |
| 90° | 180° | 0.50419 | 0.37724 | 1.75 to 2 | 2 |
| 0° | 45° | 0.31487 | 0.61504 | 0.5 to 1.75 | 2 |
| 315° | 0° | 0.66249 | 0.81678 | 1.75 to 2.875 | 2 |
| 45° | 135° | 0.26272 | 0.51828 | 1.375 to 2.5 | 1 |

(Lengths are rounded to five places.)

**It follows the order of the join's segments.** Of 30 drawn orders of that union the review saw 13 build main's body and 17 refuse. Of 40 drawn on the branch of `a-held-ring-goes-where-its-partner-is`, 18 build it and 22 refuse, so that rule does not take it.

**Not traced.** Which end, and what stands at it.

No order builds another body.

**Done when** the union builds main's body in every order drawn.

## 2026-12-26 — traced, and not the kept edges' walk

`a-fate-cut-touch-end-on-an-edge-of-its-faces-division-is-unplaced` cures the same words where a kept
edge raised them; no operation of its two drawn sets says them any more. This document still does, in
the same orders.

- **It is a pierced corner.** Two corners of the lump pierce the slab's top at (1.75, 2, 1), and the
  slab's division holds three vertices at that point. `cut` places the dropped sector there by the
  first ring among `pierce_rings` that the vertex pierced, with its null-edge copies
  (`KeptAt::Pierced`, `piece_holding`, `HeldAt::RingVertex`). Those are two of the three. The corner
  that holds the sector is at the third, so no corner is found.
- **Which vertices end up there follows the join's order**, and so the refusal does.
- **A way through, not tried:** where the face is in pieces, ask `lies` for every vertex of the
  division at the point, as the arm without a ring already does. `end_at` offers every ring for the
  same reason.
