---
id: the-fixed-64-piece-locus-reads-a-useless-run-on-a-very-eccentric-conic
kind: issue
title: The edge-run locus cuts a conic into a fixed 64 pieces, so on a very eccentric ellipse (semi-major ~1e5 m) it reads a run of 1e-5 m where the true run is ~4.5e-3 m
status: open
opened: 2026-12-17
priority: P2
cost: M
---


## Finding

The edge-run locus (`crates/geom-brep/src/extent.rs`, `Locus::Pieces`, `:2340`) cuts any carrier other than a line or a circle into `2^LOCUS_HALVINGS` = 64 pieces (`:2320`), whatever the conic's size. A station's distance is read against the pieces' covers.
- On a very eccentric ellipse, each piece's cover is huge. The turned sliver's section ellipse (`a_rigid_turn_keeps_a_slivers_volume`, `POSES[0]`) has a semi-major axis of about 1e5 m, and its run from edge 14 reads 1.0e-5 m, against a true run of about 4.47e-3 m.
- A run read that loose is useless to any reader that levers by it. It is evidence for the parked `a-run-behind-a-verdict-is-a-bound-read-at-a-resolution-chosen-ahead-of-the-decision`: the resolution is fixed ahead of the decision it serves.

Found in `embedgate`'s `departure-does-not-converge-along-a-cylinder-planes-shared-edge-on-the-turned-sliver` (the two Opus designers' reconciliation, 2026-12-17).

## What closes it

The locus refines where a station's reading needs it, rather than at a fixed count. Or the run lever is retired (`embed/no-run-gate`), and the reading is kept only where a run is still read. Pinned by the sliver's edge run reading within a small factor of 4.47e-3 m.
