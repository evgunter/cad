---
id: two-faces-along-a-spline-edge-that-nearly-meet-exhaust-the-sheet-proof
kind: issue
title: Two sound pieces along a spline wall's edge refuse at rest where their faces come near each other
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Two edges that run together beside a spline face pass the gate where their
faces are shown to keep apart all along the run
(`crates/topo/src/census/run_sheets.rs`, `keep_apart`). The proof compares
pieces of the one edge with pieces of the other, and gives up after 4,096
pairs with `CurvedUnread::SheetsNotShownApart`. Sound pairs whose faces come
near each other need more. A slab over a unit cube whose top bulges beside the
shared edge to a slope of 0.5, by the slab's own slope, in a dev build at
eps 1e-9:

| Slab's slope | Gap | Pairs needed | Time to prove | Answer |
| --- | --- | --- | --- | --- |
| 1.0 | 0.5 | 1,133 | 0.17 s | shown apart |
| 0.7 | 0.2 | 1,822 | 0.28 s | shown apart |
| 0.6 | 0.1 | 2,716 | 0.42 s | shown apart |
| 0.55 | 0.05 | 4,000 | 0.61 s | shown apart |
| 0.51 | 0.01 | 9,070 | 1.4 s | refuses |
| 0.501 | 0.001 | 29,740 | 4.6 s | refuses |

An oblique cone in a conical hole is refused alike when their walls nearly
meet along the ring they share. No operation is known to reach the refusal:
the cuts of a loft at a waist that were run need a few hundred pairs.

What would lower the count: an enclosure of each sheet that is of second order
in the piece's length, where it is of first order now, so that near a slope
the pieces need not shrink with the gap.
