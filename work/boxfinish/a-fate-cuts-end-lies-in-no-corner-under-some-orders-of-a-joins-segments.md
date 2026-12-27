---
id: a-fate-cuts-end-lies-in-no-corner-under-some-orders-of-a-joins-segments
kind: issue
title: A fate cut's end lies in no corner of the dropped face under some orders of a join's segments, so a union of a slab and a lump refuses
status: closed
opened: 2026-12-25
closed: 2026-12-26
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

## 2026-12-26 — closed, with the kept edge's walk (PR 11747)

- **It was a pierced corner, where a piece of the divided face passes the point twice.** Two of the
  lump's corners pierce the slab's top at (1.75, 2, 1), and no ring serves the one that is asked. So
  the division is asked which vertices stand there (`fate::lies`), and it named one for each piece.
  The corner that holds the sector was at the other vertex of the same piece. Which of the two is
  named follows the join's order.
- **`lies` now gives each vertex with its null-edge copies**, to this reading and to a touching end's
  alike.
- The union builds main's body in the join's own order and in each of 40 drawn ones. The document in
  hundredths, which refused too, is a row:
  `a_kept_edge_is_laid_along_its_dropped_face::a_piece_that_passes_a_pierce_twice_holds_its_corner_at_either`.
