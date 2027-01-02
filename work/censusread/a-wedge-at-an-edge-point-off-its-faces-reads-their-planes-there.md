---
id: a-wedge-at-an-edge-point-off-its-faces-reads-their-planes-there
kind: issue
title: A wedge of material read at a point off its faces charges nothing for how their planes turn on the way to the edge
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Found in review of PR 11070, 2026-12-25 (CENSUSREAD, `edge-direction-error`).
**By arithmetic; no body shows it yet.**

## The reading

Two edges that run together have their material read by the wedge at each
(`wedge` in `crates/topo/src/census.rs`): the sheet of a face is its normal
crossed with the edge's direction, both at one point `q`. That point is on the
edge's carrier. A certified carrier stands up to `ε` off its two faces, and the
normal is read at `q`'s foot on each, which is not where the edge is.

Let `r = r₁ + r₂` be what `q` stands off the two faces, `θ` the angle between
their planes and `κ` the sum of their curvatures. The true edge passes within
`ρ = 2√2·r/sin θ` of `q`, and the two normals turn by up to `κρ` on the way.
So the angle between two sheets can be off by `κρ`, to first order, and the
reading by `κρ·l` over the edge's length `l`. `turned_band` charges the error of
the edge's direction alone, which moves the reading to the second order.

At `κ = 1/m`, `sin θ = 0.1` and `r = 1e-9` that is about `3e-8·l`, against a band
that ends at `1e-8`. At `θ` near a right angle it is `3e-9·l`. It is of every
curved edge between faces that bend, a conic's as well as a spline's.

A corner's planes are charged for the same thing (`link::Dir::tilt`): a point
there is a vertex, and `r` is most often zero or far under `ε`.

## Why it is not charged

At a point inside an edge `r` is what the fit leaves, and it is of the order of
`ε` for any fitted edge. Charging `κρ·l` would take every zero between two
edges with `κl` near 1 for undecided, and two solids that rest along a spline
edge read just that zero.

## Done when

- The two normals are read where the edge is: at the point nearest `q` that is
  on both faces, or with the turn from `q` to there taken off them.
- What is left of `κρ·l` is drawn out of the band by `turned_band`.
- A row has two edges whose sheets read as resting and are not, or the other
  way, for a point `ε` off a pair of faces at a small angle.
