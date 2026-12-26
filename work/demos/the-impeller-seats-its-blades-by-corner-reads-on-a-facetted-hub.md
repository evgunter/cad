---
id: the-impeller-seats-its-blades-by-corner-reads-on-a-facetted-hub
kind: unit
title: The impeller's hub is a 24-gon for a refusal that is gone, and its ring axis is built from corner reads
status: closed
opened: 2026-12-26
priority: P2
cost: M
closed: 2026-12-26
pr: 11446
branch: demos/heatsink-impeller
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). In `demos/tour/src/impeller.rs`:

- the hub is a 24-gon written with sines and cosines, because `pierce-ring-has-no-join-arm` refused a round one. That row is closed, so `LoopProgram::circle` is the hub, and the blade count no longer has to divide 24;
- the blade ring's axis is read off two frames built from corners and slid onto the hub's centre (about 60 lines). Both parts are drawn about their own origin, so the blade can be seated as the heatsink seats its fin, and the ring turned about `RingAxis::Target(TargetAxis::Z)`.

This is the impeller half of `a-frame-built-from-corner-reads-where-a-datum-reads-naturally`.

## Closed (2026-12-26, PR 11446)

The hub is `LoopProgram::circle`. The blade is seated up it by a slide,
as the heatsink's fin is, and the ring turns about
`RingAxis::Target(TargetAxis::Z)`: no frame is read off a corner. The
volume is held to its closed form at 6, 8 and 12 blades, and
`demos/tour/tests/impeller.rs` holds it and every blade's corners at 6
and 7, since a count need no longer divide 24. `world::frame_on` had no
other caller and is gone.
