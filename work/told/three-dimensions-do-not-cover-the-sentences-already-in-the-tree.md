---
id: three-dimensions-do-not-cover-the-sentences-already-in-the-tree
kind: issue
title: Length, angle and dimensionless do not cover the units sentences already write
status: open
opened: 2026-11-20
priority: P2
cost: E
design: true
---


Found by the review of the told-quantity build (PR 7159).

`geom_core::Dimension` is length, angle and dimensionless, as
`crates/geom-core/README.md`, "A number told to a person", ratifies.
Sentences already in the tree write other units:
`crates/geom-brep/src/offset_meters.rs` (the `MeterError::NormalFloor`
arm of its `Display`) writes "its length {} m² per unit parameter area
over speed {} m". The sweep that reaches it has to tell an area either
as a `Length` (the wrong grid: ε caps it, and the unit word is wrong) or
as `Dimensionless` with a hand-written `m²` after it (a unit word
outside the type, which the notation-taking rendering then cannot
convert).

Not searched: how many such sentences there are. The explorer's count of
150 to 200 arms on the parent row did not sort them by unit.

**The question.** Whether the dimension set grows (area, curvature, a
per-parameter rate), becomes a power of length the type carries, or
those sentences are reworded to tell lengths.

## Read 2026-12-26 (nothing run)

How many sentences write a unit outside the three dimensions: a search of `crates/*/src` for a formatted value before `m²`, `m³`, `m^2` or `m^3` finds few.
- Area per parameter area: one, the `offset_meters.rs` arm the row names.
- Volume: the larger group, all in `crates/topo/src/props.rs`: the volume claim's refusals and recourses (a tolerance "of at least {} m³", "widen its range to [{}, {}] m³", "the volume lies in [{lo:e}, {hi:e}] m³") and a margin's own `Display` ("its volume reads {:e} m³"). The row does not name volume as a candidate, and some of these are offers.
- `pncad-py`'s `MassProperties` and `MassMeasurement` strings also write m^3 and m^2.

The search cannot see a unit written apart from its number, or a curvature or rate spelled in words ("m per chart unit" in `SsiError`). So the choice of dimension set has to cover volume, not only area and curvature.
