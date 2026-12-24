---
id: a-fitted-band-is-derived-only-at-f64
kind: issue
title: A fitted blend band can be made and certified only at f64, so a filleted tee does not replay over a parameter box
status: parked
opened: 2026-12-24
priority: P2
cost: H
blocked_on: [a-fillet-along-two-crossing-cylinders-refuses]
---


A fit is derived only at `f64`, as an offset's is (`OffsetFitLane`; every
other scalar refuses `ApproxLaneUnsupported`). The band of
`a-fillet-along-two-crossing-cylinders-refuses` inherits that, so a tee
with a fillet cannot be certified over a box of its parameters. The
blend's predicates do run there.

By C6 (`crates/geom-brep/README.md`) the fit's structure is chosen at
`f64` and its values and certificate are the scalar's, so nothing in the
design stands in the way.

## Done when

The tee's fillet builds and certifies at `Interval`, over a box of its
radius.
