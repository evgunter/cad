---
id: a-ring-and-peg-with-no-junction-refuse-by-two-names-in-the-two-orders
kind: issue
title: A ring and a peg that make no junction are left unrouted in one order and refused as an unsupported tangency in the other
status: open
opened: 2026-12-24
priority: P3
cost: E
---

Found by PR 10733's review (branch `review/rim-crossings`, `crates/sweep/tests/rv_pegs.rs`
`rv_random`). **Not traced.**

Of 300 random pegs in a full ring with a rounded top, 15 are answered `Unrouted` as
(ring, peg) and `Refused(TangencyUnsupported)` as (peg, ring). On main before that PR it
was 16. Neither is a wrong body: both refuse. What differs is what the person is told,
by the order they named the parts in.

## What done is

One answer for the pair, whichever is named first: the more exact of the two, once it is
known which that is. The order comes in where `shared_rim` takes the first operand's
circle (`crates/topo/src/rim_wedge.rs`), so
`a-face-edge-is-read-against-a-rim-that-leans-out-of-its-plane` may cure it. Look there
first.
