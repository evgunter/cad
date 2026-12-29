---
id: two-sheets-middle-bend-is-read-from-three-enclosures-whose-errors-add
kind: issue
title: Two sheets' middle bend is read as a difference of three enclosures, so its error is over twice what the bend's own form gives
status: open
opened: 2026-12-29
priority: P2
cost: M
---


`kind` (`crates/topo/src/link/second_order.rs:1248`) reads how two tangent
sheets part over a wedge from `u₀` to `u₁`. Its middle term `b₁` is

`(rise(u₀ + u₁) − rise(u₀) − rise(u₁)) / 2(1 + u₀·u₁)`,

and each `rise` is a separate enclosure of the two faces' normal sections.
In `Interval` the three errors add, though the difference is one number: the
bend's own form between the two rays, `u₀·H·u₁`.

**Measured** 2026-12-29 at the link, on EMBEDGATE's PR 12167, at ε = 1e-12,
turned, 57 m from the origin (the point (50, −25, 12.5)): a rod of radius 1
against a wall of radius 0.5, touching along a line that ends inside the wall.
The true `b₁` is 0.

| read as | `b₁` | the gap over a metre |
|---|---|---|
| three enclosures | [−2.48e-12, 2.50e-12] | up to 1.25e-12, past ε: refused undecided |
| `u₀·H·u₁` | 2.23e-12 wide, 2.2 times narrower | under ε: rests |

- The refusal is safe. It is at `Interval` only: `f64` answers.
- Walls of radius 2, convex and hollow, rest at the same point.
- At 1.37e-12, the least ε that main's tests run at, this pose rests as it
  is. A wall of radius 0.05 is refused from 6 m on, and with `u₀·H·u₁` from
  57 m on.

**Wanted:** `b₁` read from the bend's own form. It is the same quantity in a
narrower enclosure. An answer that moves from refused to certified needs its
own reason.
