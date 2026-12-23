---
id: the-carry-clears-a-curved-partner-on-a-world-box
kind: issue
title: The carry's clear-of-the-partner reading boxes the wall along the world's axes before turning it into the partner's frame
status: open
opened: 2026-12-23
priority: P3
cost: E
---


Filed by the `sectarms/spline-node-at-rest-osculating` lane (PR 9826).

`Reader::clears` (`crates/geom-brep/src/pair_section/spline_implicit/cells.rs`)
reads the partner's form over a box of the wall along the world's axes,
met with its parent's, and turned into the partner's frame. A rigid map
that carries the pair widens or narrows that box by more than rounding,
which `docs/DESIGN.md` [tolerance.residuals] rules out for what a
certificate reads. `ssi::enclose::ChartPhi`'s readings write the wall in
the partner's frame before boxing it (`ChartPhi::seat`).

The reading is sound, and a cell it does not clear is cut again, so what
moves is the cost and where a cell budget runs out. Neither is measured.

## Done when

The carry's cells read the partner through `ChartPhi::seat`, with a row
that turns the pair.
