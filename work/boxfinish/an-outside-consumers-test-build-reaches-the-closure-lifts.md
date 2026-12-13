---
id: an-outside-consumers-test-build-reaches-the-closure-lifts
kind: issue
title: An outside consumer's test build reaches geom-core's closure lifts (Stated, StatedTry): demos/tour turns test-support on for its tests
status: open
opened: 2026-12-13
priority: P3
cost: E
---


Found by the storing door's review (`the-storing-door-admits-at-a-dual-on-the-value-channel`).

`geom_core::lift::Stated` and `StatedTry` (`crates/geom-core/src/lift.rs`, `Stated`, `StatedTry`) are lifts that wrap a caller's closure, gated `cfg(any(test, feature = "test-support"))`. A `Lift` is sealed so that a holder of a size or a decided witness crosses scalars only by a map that keeps both (the module docs); a closure lift keeps what the closure keeps. `demos/tour`, an outside consumer of the public API, turns `pncad`'s `test-support` on (`demos/tour/Cargo.toml`, `[dev-dependencies]`, "the suite reads a refused face's kind off the result gate's record"), which forwards to `topo/test-support` and from there to `geom-core/test-support` (`crates/topo/Cargo.toml` `[features]`).

What the reach is, measured: only the tour's TEST build carries it. No normal build of any root turns `geom-core/test-support` on (`cargo tree -e features,normal -i geom-core`, in the workspace and in `demos/tour`: no `test-support` edge), so the tour's bin and every shipped build hold no closure lift. The review's route through it (a `Proposal` handed to a closure by the scalar map) is closed by the storing door's unit: `Proposal` and the types it holds have no map.

Wanted: a ruling on whether an outside consumer's tests may hold a closure lift. If not, the tour reads the refused face's kind through a door that needs no `test-support`, or `test-support` stops forwarding to `geom-core`'s lifts. If so, close this row with that sentence in `lift.rs`'s docs.
