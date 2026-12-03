---
id: a-cell-holding-a-tied-vertex-refuses-second-order-at-once
kind: issue
title: Until the second-order arm lands, a cell holding a tied vertex tier 3 decided refuses Uncertified{Vertex(v), SecondOrder} at once instead of walking to the floor
opened: 2026-12-03
priority: P0
cost: M
status: parked
blocked_on: [tier-3-decides-a-tied-vertex-and-keeps-it-as-a-fact]
refs: [a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth, 8059]
---

## What

Decided on PR 8059 (Ev, 2026-12-03), the interim the PR body set out: until the second-order arm is
built, a cell holding a tied vertex that tier 3 decided refuses
`Uncertified { shared: Vertex(v), arm: SecondOrder }` at once, as an
`EdgeClass::End` edge does today (`clearance.rs`, the `SecondOrder`
arm near :2470), instead of walking every cell that holds the vertex
to depth 40 and refusing there unnamed.

The question reads the tie from the verdict
(`tier-3-decides-a-tied-vertex-and-keeps-it-as-a-fact`) and decides
none of it.

## Witnesses

The horn and the lens rows on
`a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth`,
and the plane-tangent-to-a-hole witness on
`a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local`:
each refuses typed, naming its vertex, at depth 0 or at the first cell
holding it.

