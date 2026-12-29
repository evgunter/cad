---
id: a-drawn-crossing-loses-its-spine-in-the-blend-fit
kind: issue
title: A crossing drawn at random loses its spine: blend_fit's an_ordinary_crossing_fits_wherever_it_is fails on one seed
status: open
opened: 2026-12-29
priority: P2
cost: E
---

`geom-brep blend_fit::kinds::an_ordinary_crossing_fits_wherever_it_is` (`crates/geom-brep/src/blend_fit/kinds.rs`) failed once on a
random draw: `SpineLost`, with an advance of 0.68. `CAD_FUZZ_SEED=0x45db83177bf83971`. Reported by BAND's lane on 2026-12-29; not run again here.

## Done when

The seed is replayed, and the crossing fits, or the row's draw leaves out what the fit does not promise.
