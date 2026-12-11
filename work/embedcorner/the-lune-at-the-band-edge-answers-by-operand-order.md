---
id: the-lune-at-the-band-edge-answers-by-operand-order
kind: issue
title: one cap exactly at the lune's band edge √(2Kε) answers by operand order: A ∪ B builds where B ∪ A refuses ResultInvalid
status: open
opened: 2026-12-05
priority: P3
cost: C
---


Filed 2026-12-05 by the EMBEDCORNER gate-standing lane, from the second review of PR 8269 (MINOR-2, `review/gate-standing.md` on `embedcorner/review-gate-standing-2`).

## Finding

`sweep`'s rim row (`crates/sweep/tests/bisector_nodes.rs`, `a_rim_near_a_node_answers_alike_in_either_operand_order`), pose *one cap*: `B` capped `d` off the meeting point, so a result keeping `B`'s cap keeps a lune `d²/2` wide beside `A`'s wall.

- At `d = √(2Kε)` (1.41421e-4 at `Tol::witness()`), where `d²/2 = Kε` exactly, `A ∪ B` builds and `B ∪ A` refuses `BooleanError::ResultInvalid` with two `TieRefused::Narrow(TieGap::InBand)` findings. `B ∖ A` refuses; `A ∩ B`, `B ∩ A` and `A ∖ B` build.
- At 0.99 and 0.999 × the edge all three keepers refuse alike; at 1.001, 1.01 and 1.1 × the edge all six cells build.
- **Pre-existing on main**: run on `origin/main` at `ae1a3fad0b` at the edge, `A ∪ B`, `A ∩ B`, `B ∩ A` and `A ∖ B` build, and `B ∪ A` and `B ∖ A` refuse `ResultInvalid` with the same two findings (there standing `Aborts`, as every gate refusal did before PR 8269).
- The row's offsets jump from `1·√escalate` to `2·√escalate`, so it never reads the edge; its doc names this row as the one exception to "alike".

The edge is a boundary point of the band, so a split by operand order is a reading at rounding there: the two orders build the lune's width from operands minted in a different order, and the decision lands each side of `Kε`.

## Fix

Either show the two orders read one width at the edge (one minting order for the lune's two edges, or a width read off the operands rather than off the result), or pin the edge as a straddle both orders refuse alike. Then add `√(2Kε)` to the row's offsets.
