---
id: a-wall-exactly-the-band-high-reads-in-band-by-its-readings-own-rounding
kind: issue
title: A wall exactly the band high (Kε) reads in band by the rounding of its own run, so a door that built it refuses it
status: open
opened: 2026-12-23
priority: P3
cost: M
---


## What is read

A wall `Kε` high parts from its neighbour by `Kε`, which decides (`>=`).
The meter reads that height as `sin θ·R`, with `R` a distance between
points at the body's own coordinates and the sine off normalized normals
(`crates/geom-brep/src/face_parting.rs`, `at_run`). For the slab `2 × f·Kε` of
`crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs`:

| ε | scalar | read | short of `Kε` by |
|---|---|---|---|
| 1e-6 | `f64` | 9.99999999998744e-6 | 1.3e-17 |
| 1e-6 | `Interval` | [9.999999999985003e-6, 1.0000000000064397e-5], the slab `3.7e-12` of itself past `Kε` | 5.2e-17 with that |
| 1e-12 | `Interval` | [9.99997546655764e-12, 1.0000058659196884e-11], the slab `2⁻²⁸` of itself past | 2.5e-17 |

So the extrude refuses `SliverRim` a slab that is not within the band. The
loss is a rounding of the coordinates, not of the height, so it is worth
up to 5e-6 of the height at 1e-12. The refusal is sound and names the edge.

Extruded away from the origin the stored height is itself rounded (up to
`6e-7` of `Kε` a hundred units out), and a refusal there is the body's own.

## What it moved

- That slab's fixture builds its band-edge heights past `Kε` by `2⁻³⁹` of
  themselves at `f64` and by 7.5e-17 at `Interval` (`Row::edge`), and
  places them after building.
- `crates/topo/src/tongue_rows/rows.rs` at ε 1e-6: the settings
  `t = 1e-3, y₀ = 1e-2` have walls exactly `Kε` high. One such setting of
  the far corner is no longer read at `f64`, and three at `Interval`.

## Wanted

The height of a face over its neighbour's plane read as one difference of
stored coordinates, where the face is a plane's: then the fixture's nudges
go and the censuses return to 27.
