---
id: the-lift-states-one-held-line-breaks-its-runs-and-gives-a-joint-whole
kind: unit
title: the lift states one held line (a harmonic image with a constant channel is a coordinate line), breaks its runs at a singular joint and at a reversal, and gives each joint whole
status: dispatched
opened: 2026-12-05
priority: P1
cost: H
branch: embed/joint-lift
---


## Why

Ev approved on PR 7991 (2 Dec) that the embedding certificate read each
joint of a loop once, from the lift
(`work/embed/a-vertexs-reading-on-an-edge-is-spelled-privately-by-each-reader-that-joins-at-it.md`).
A measurement lane then read main (`00b58e1e4`, 5 Dec; probes on
`origin/embed/joint-probes` at `16fa83eb7`, not for merging) and found
the lift cannot serve that yet. This unit is the lift's half; the
certificate's half is that row, parked on this one.

## Measured (default ε, cargo's `test` profile)

- **A stored row on a cylinder, torus or sphere body is
  `Pcurve::Harmonic`**: all 22 rows of the three-arc disc's curved
  faces in four poses, and the octant's sphere face.
  `LiftedRow::held_line` reads `IsoLine` and `IsoArc` only, so on those
  bodies `Lift::corner` never fires, `joint_point` is the entering
  image's own value and not the meet, `stored_corners` is
  `[None, None]`, and `Lift::runs` answers `NotHeld { row: 0 }`.
  `clearance::iso_of` alone reads a harmonic's constant channel as a
  line (the row `two-definitions-of-a-coordinate-line-lifts-corner-and-clearances-iso-of`,
  claimed here from EMBEDWALK). Which stored bodies carry iso rows was
  not measured.
- **`Lift::runs` joins across a pole and across a reversal**, in code
  and not only in `HeldRun`'s doc (the row
  `held-runs-doc-says-consecutive-images-on-one-axis-are-one-line-which-is-false-at-a-pole`,
  claimed here from CHARTTAIL). Stated rows, columns `u = π` and
  `u = 3π/2` meeting at `v = −π/2`: one run on axis U with both as
  members. Two rows on `v = 0` running opposite ways (rates `+0.526`,
  `−0.263`): one run. `runs` groups by axis alone.
- **Two rows of one line a rounding apart are faithful to two carriers
  a rounding apart.** The mirrored three-arc disc's foot parallel:
  rows hold `v = 0.0`, `4.0145664570445617e-16`, `0.0`; the middle
  edge's stored circle has its origin two ulps off in z and its radius
  one ulp off, and `Δz · axis_z / minor radius` matches the held value
  to 14 digits. The derivation is not at fault; the fillet minted three
  circles ulps apart. So the run rule stands: one run. (A run's line as
  one enclosure of its members' stated lines was not built by this unit:
  no reader of `Lift::runs` reads one; the certificate's half builds it
  if it needs it.)
- **The placed clip line and the joint agree after a whole-turn wrap to
  one ulp, not always exactly** (272 row/column joint ends on 15
  bodies, both scalars): the turn counts always agree; the hull of the
  line's value and the row's own end holds the placed line on the
  sheet it was computed on and misses it by one ulp at `τ` on a
  neighbouring sheet at 11 (f64) and 5 (`Interval`) ends, because
  `x + τ·k` rounds out an ulp where `x ≠ 0`. That is the
  certificate's half's business (wrap the joint once and read the
  placed line from the same wrap).

## Spec

In `crates/topo/src/pcurves/lift.rs` and its readers' rows; no change
to `injective.rs` or `clearance.rs` beyond `iso_of` becoming a call.
1. **One held line.** `held_line` reads a `Harmonic` image one of whose
   channels is constant (an `Angle` of winding 0; a `Free` channel with
   `a = b = l = 0`) as the coordinate line `iso_of` reads, and
   `clearance::iso_of` reads it through the lift's reading. The meet at
   a row meeting a column then fires on harmonic rows for every reader
   of the lift (`props::quad_lane`'s `joint_defect`, `chart_region`,
   `spline_trim`, `replace_face`, `boolean::spline_known`): each is
   measured before and after.
2. **Runs break** at a joint on the chart's singular set (the vertex's
   incidence, already decided) and where the rate's sign reverses.
   `HeldRun`'s doc says so.
3. **A joint whole**: one accessor giving a joint's point, the arriving
   and the entering image's own values there, and its kind (a row
   meeting a column; a cut between two images of one line; an image
   that is no line; a joint on the singular set). `joint_point` keeps
   its ratified reading for the readers at `f64`.

Letter H. Tier: dual (the lift is read by the volume certificate, the
region reader, the spline trim and the boolean, so a change to what a
coordinate line is reaches all of them and is hard to take back).

## 2026-12-06: what landed (`embed/joint-lift`, PR 8362)

Measured against main, CI's test profile (opt 1, line tables, LTO off,
`CARGO_INCREMENTAL=0`).

- **One held line** is EMBEDCHART's `geom_brep::Pcurve::coordinate_line`
  (`clip-end-k`, PR 8328), landed while this unit was in flight, read
  unchanged: the lift's corners and runs and `clearance::iso_of` read it.
  Where a definition admitting a constant channel beside a non-linear one
  would differ: 82 stored images (a probe at `PcurveCache::certify`,
  which is not the only door that makes a stored row: `stretched`,
  `mirrored_v`, `restated` and the fitted, general and projected
  certifiers were not probed), every one a cylinder ruling at the
  symbolic scalar, none in the tour (0 of 5827); filed on PCERT. The
  certified zero this unit first added left it, filed whole on SCALAR
  (`a-structural-zero-is-read-off-an-intervals-bounds-with-its-decoration-unasked`).
- **Joints are decided once, with their incidence** (`Lift::joints`,
  `LiftJoints`, `JointWhole`, `JointKind`): the kind of each joint
  (`Unjoined`, `Singular`, `Unheld`, `Corner`, `InRun`, `Reverses`), its
  point read off the kind (the meet at a `Corner`, the entering value
  elsewhere), and both images' own values. Incidence is the walk's own
  reading (`singular_at`) at the caller's band on the chart the lift was
  lifted on; no reader states it. `Lift::runs` reads the kinds: a run goes
  on only across `InRun` (one axis, both rates proved one sign, off the
  singular set). No reader of the kinds lands here (the certificate's
  half reads them); `trim_rectangle` groups its rows itself and asks no
  incidence, since its band (the caller's measurement tol) need not be
  the mint's. A joint's one enclosure was not built: it has no reader
  here, and is named on the certificate's row.
- **`chart_region`** reads the joint for every image on a coordinate
  line. Two pinned verdicts turned, at 6 and at 10 periods: the
  pole-slit row's face that refused `TouchingBoundary` on a seat corner
  read ulps off `π` through the image's map now reads as its principal
  twin.

What else moved: nothing measured. Reader rows, the sweep injectivity
suite at three ε, the volume certificate's every logged bound, the
fast sets of topo, sweep, mesh and editor-core, and the tour walk, each
against main. These counts are a measurement on the suites as they
stood, with no guard: a later stored row changes them silently, which
is why each is stated with its population.
