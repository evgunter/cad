---
id: the-tour-draws-no-profile-on-a-faces-trace
kind: issue
title: The tour draws no profile on a face's trace: pncad::trace is used by no demo
status: closed
opened: 2026-12-10
priority: P1
cost: M
closed: 2026-12-26
pr: 11496
---


`pncad::trace` (`crates/pncad/src/trace.rs`; D10 "Constructing a
coincidence", INTENT stage 6 C) landed around 2026-10-29: a profile
drawn on a frame of a body's space, step by step, whose steps may run
to a face's trace (`drawn_profile` at `:247`, `onto_trace` at `:198`,
`sketch_trace` at `:330`, with `of_steps`, `then_steps`, `along_trace`,
`arc_about`, `chain_loops` and `passage`). No demo calls any of it: a
search of `demos/` for those names finds nothing.

Every profile the tour draws is free: written in the PATHS lattice and
lifted (`LoopProgram::from_recorded`, `demos/tour/src/bracket.rs:132`),
or given as coordinates. None of them reads where it meets a face. Yet
"draw up to that face" is one of the most common things a person does
when sketching on a part. The only caller outside the crate is
`crates/pncad/tests/all.rs` (`:7390`).

**What would close it.** In order of preference:

1. An existing document scene that draws a profile on a body and
   places its ends by hand-computed coordinates where they meet a
   face (a boss, a rib or a cut run to a wall) draws it with the trace
   door instead. Its digest may move.
2. Failing that, a new montage stop: a rib or a gusset drawn on a
   face of a part and run to the trace of the next face, then
   extruded and unioned.

Rows already here say where the door refuses (tangent, bulge and via
arcs; spline faces; indexed families). A scene that meets one of them
gap-comments the site and cites the row; that is a finding, not a
reason to pick a different scene.

## Read 2026-12-26 (nothing run)

Two sentences checked. A search of `demos/` for `drawn_profile`, `onto_trace` and `pncad::trace` still finds nothing. But `crates/pncad/tests/all.rs` is no longer the only caller outside the crate: the viewer calls it too, `Chain::of_steps(..).onto_trace(..)` in `crates/viewer/src/sketch.rs`, and `chain_loops` and `sketch_trace` in `crates/viewer/src/session.rs`.
So a worked use of the door exists to copy from, and what is missing is the scene alone.

## Closed

Option 1. The `clevis` (`demos/tour/src/clevis.rs`, `ear_outline`) sketches
its ear on a plane of the foot's space, with its sides drawn down to the
trace of the foot's top, where the ear was typed at the foot's height and
slid there. The foot's height is a variable, and the stop thins it in one
edit: the ears still stand on the foot, at the closed form for that
height. The hub is drawn on the ear's outer face with `draw_on_face`.

One finding: `work/refs/an-extrudes-side-wall-has-no-name-door.md`. The
ear cannot be drawn this way in Python yet, since a Python `Chain` cannot
close on a smooth seam
(`work/pydoor/python-writes-no-formula-into-a-path-step.md`, option 2).
