---
id: the-lift-states-one-held-line-breaks-its-runs-and-gives-a-joint-whole
kind: unit
title: the lift states one held line (a harmonic image with a constant channel is a coordinate line), breaks its runs at a singular joint and at a reversal, and gives each joint whole
status: parked
opened: 2026-12-05
priority: P3
cost: E
branch: embed/joint-lift
rides_with: a-vertexs-reading-on-an-edge-is-spelled-privately-by-each-reader-that-joins-at-it
blocked_on: [a-vertexs-reading-on-an-edge-is-spelled-privately-by-each-reader-that-joins-at-it]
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
  circles ulps apart. So the run rule stands: one run, its line the
  enclosure of its members' stated lines.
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

## 2026-12-06: what landed with `embed/harmonic-corner`; the rest travels with the certificate

The unit was built whole on `embed/joint-lift` (PR 8362) and split at
the orchestrator's ruling (2026-12-06). Its reader-bearing part landed
from `embed/harmonic-corner`:

- **One held line** is EMBEDCHART's `geom_brep::Pcurve::coordinate_line`
  (`clip-end-k`, PR 8328), landed while this unit was in flight, read
  unchanged. Where a definition admitting a constant channel beside a
  non-linear one would differ: 82 stored images (a probe at
  `PcurveCache::certify` only), every one a cylinder ruling at the
  symbolic scalar, none in the tour (0 of 5827); filed on PCERT. The
  certified zero this unit first added left it, filed whole on SCALAR
  (`a-structural-zero-is-read-off-an-intervals-bounds-with-its-decoration-unasked`).
- **`chart_region`** reads the joint for every image on a coordinate
  line (`pcurve_entry`, through `Lift::joint_point`'s meet). Two pinned
  verdicts turned, at 6 and at 10 periods: the pole-slit row's face
  that refused `TouchingBoundary` on a seat corner read ulps off `π`
  through the image's map now reads as its principal twin.
- **Its vertices move** where an image's own end and the joint it is
  passed differ, which nothing bounds, so no guard holds the figure. A
  probe in `pcurve_entry` (the joint against the harmonic arm's own
  value), over the topo, sweep, mesh and editor-core fast sets at the
  default ε and the topo and sweep reader rows at 1e-6 and 1e-12, read
  3348 vertices of built bodies in 34 tests; 746 moved, by at most
  3.55e-15 (8 ulp: the pole-slit row's seat corner at 6 periods,
  `0x400921fb54442d20` to `0x400921fb54442d18`, `π`) save one, a peg a
  kilometre from the origin (`topo`
  `mate5_cyl_eps_rung::a_far_peg_levers_its_tilt_from_its_own_origins`,
  `u` from `1.2` to `1.1999999999345605`, 6.5e-11), whose verdict holds.

The joint record (each joint decided once with its incidence, its kind,
its point and both images' values) and the run breaks at a singular
joint and at a reversal stay on `embed/joint-lift` @ `42a1aecdf4` and
travel with the certificate's half
(`a-vertexs-reading-on-an-edge-is-spelled-privately-by-each-reader-that-joins-at-it`,
"The lift's half is built and waits here"), the one reader of them.

What else moved, against main `a0dccd2383`, `ci` profile: nothing.
The topo reader rows at three ε, the sweep injectivity suite with its
slow rows at three ε (its reds are main's, the same names on both), and
the tour walk's 85 stops. `lift.rs` and `quad_lane.rs` have no diff, so
the volume certificate was not re-read.

## 2026-12-17: PR 8362 closed; what the redraw starts from

PR 8362 is closed; the branch `embed/joint-lift` at `42a1aecdf4` is
kept. Two things landed on main after its head, and the unit is drawn
against them when the certificate's row dispatches it:

- Ev's answer on `[ev]` PR 8697: a joint on the singular set holds the
  singular line it walks, as a label stored with its element and read
  with no band
  (`work/charttail/a-joint-on-the-singular-set-holds-the-line-it-walks.md`,
  "Coupled work: EMBED's joint record"). `Lift::joints` loses its band,
  its `singular_at` loop and its `Indeterminate`.
- EMBEDSMOOTH's `Lift::joint_reading` (PR 8821;
  `crates/topo/src/pcurves/lift.rs`) reads a joint as the per-axis hull
  of its meet and both images' values. `JointWhole` builds on it, or is
  absorbed by it; it does not spell a second joint point.

## 2026-12-24: what of it is still wanted

The probes on main (the certificate's row, "the three probes run on main")
leave one piece of this unit with a reader: `Lift::runs` breaks where the way
along the line reverses, with `HeldRun`'s doc and the rows of
`joint_kind_rows` that hold it. In the probe that alone was enough at a pole.
`LiftJoints`, `JointWhole` and the band they take are not wanted:
`Lift::joint_reading` and Ev's answer on PR 8697 overtook them. So the row is
P3 and easy, and goes with the certificate's second step.
