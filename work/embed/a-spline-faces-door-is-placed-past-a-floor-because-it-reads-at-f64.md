---
id: a-spline-faces-door-is-placed-past-a-floor-because-it-reads-at-f64
kind: issue
title: A spline face's point door reads at the body's scalar, so placement keeps a rounding floor that a reading at Interval would not need
status: open
opened: 2026-12-23
priority: P2
cost: M
---

`placement_band` (`crates/topo/src/cell_region.rs`) places a spline face's
station at `(m, 2m)`: `m` is the trim's greatest certified error or the
`ADMISSION_FLOOR` (1.8e-12 m), whichever is more, and the station's
measured rounding. The last two are there because the door
(`spline_face_placement`, `crates/topo/src/spline_region.rs`) reads a body
at `f64` in `f64`: the station, the chart's Bézier cells, the trim's
pieces. A centre within `2m` of the trim is undecided for it, though step
1, at `Interval`, has cleared the set to within the trim's own error.

**Read at `Interval` it would need no floor**: its enclosures hold their
own rounding, and the trim's error alone would set the band.

**What stops it.** The cells, the pieces and the parity are generic over
the scalar already, but `Trim::of` (`crates/topo/src/spline_trim.rs`)
takes its lifts and joints from a `Body<T>`, and there is no body at
`Interval` to hand it. It wants that reading apart from the body: the
loops' lifts and their joints read at `T`, then lifted by their brackets,
and the chains cut from those. Its cost against the `f64` door is not
measured.

**What it buys.** On the tour nothing: all 503 stations placed on a spline
face are decided. At ε near 1e-12 the floor is wider than ε, so there a
spline face's placement is near the band's own.
