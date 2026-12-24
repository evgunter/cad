---
id: cone-fuzz-draws-a-cone-that-bounds-no-material-at-1e-12
kind: issue
title: cone_fuzz draws a cone that bounds no one material at 1e-12 (a fixture defect), seed 0x7239bed625dfd034
status: closed
opened: 2026-12-10
closed: 2026-12-24
priority: P3
cost: E
---


Seen in the R4 delta review of #8797. Hosted probe run 48648109931 ran ε = 1e-6 with the slow and default sets, on `review/atrest-linktie-r4-delta-b`. `link::cone_fuzz::the_consumers_paths_never_contradict_the_exact_oracle` failed with "ε 1e-12, cone 8, split/conic: the drawn cone bounds no one material (a fixture defect)", seed `CAD_FUZZ_SEED=0x7239bed625dfd034`.

The row draws a fresh seed each run, and the same row passed on another seed in run 48648148260. `crates/topo/src/link/cone_fuzz.rs` was not touched by #8797, and the failing path does not call `lowest_on`. The message names the fixture's own drawing: a cone whose faces do not bound one material.

## Done when

The seed is replayed on main. Either the drawing rejects that cone before it reaches the oracle, or the message is shown to be a real kernel finding and refiled.

## Closed (2026-12-24, tracker clean-up): merged into `the-cone-fuzz-draws-a-cone-bounding-no-one-material-at-a-seed`

The same test and the same message at another seed. The seed is carried there.
