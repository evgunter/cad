---
id: a-spline-faces-door-is-placed-past-a-floor-because-it-reads-at-f64
kind: issue
title: A spline face's point door reads at the body's scalar, so placement keeps a rounding floor that a reading at Interval would not need
status: open
opened: 2026-12-23
priority: P2
cost: M
---

A spline face whose stops all carry a certified error has its station placed
by its chart point, at a clearance of `CHART_ROUNDING` (1.8e-12 m) from the
trim (`chart_clearance`, `crates/topo/src/cell_region.rs`). The floor is
there because the door (`spline_chart_placement`,
`crates/topo/src/spline_region.rs`) reads a body at `f64` in `f64`: the
trim's Bézier pieces, and the arms that meter a gap. A centre nearer to the
trim is undecided for it, though step 1, at `Interval`, has cleared the set
of every point of the trim. That the floor is over that rounding is measured
on five charts
(`spline_stops::rows::the_trims_cuts_round_under_the_chart_rounding`), and shown
on none.

**Read at `Interval` it would need no floor**: its enclosures hold their
own rounding, and a station would be placed wherever step 1 clears.

**What stops it.** The cells, the pieces and the parity are generic over
the scalar already, but `Trim::of` (`crates/topo/src/spline_trim.rs`)
takes its lifts and joints from a `Body<T>`, and there is no body at
`Interval` to hand it. It wants that reading apart from the body: the
loops' lifts and their joints read at `T`, then lifted by their brackets,
and the chains cut from those. Its cost against the `f64` door is not
measured.

**What it buys.** A bound in place of a measurement, and at ε near 1e-12,
where the floor is wider than ε, the cells between the two.
