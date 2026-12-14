---
id: a-plane-curve-read-past-its-shared-edge-beside-an-unpresented-reflex-corner-cell-is-read-by-no-separator
kind: issue
title: At Interval a torus cell beside a reflex corner, its side a rounding off the corner's line, is unpresented, and the plane partner's zero curve runs on past the shared edge, which the torus carrier never reads: the bar's and the notched half donut's ops refuse at every depth
status: dispatched
branch: embedchart/plane-curve-past-reflex
opened: 2026-12-14
priority: P2
cost: M
---


## Finding

Measured by lane `embedchart/after-torus-carrier` (2026-12-14, main
`98ddaa2650`, probes `TMP_B` on `embedchart/after-torus-carrier-measure`
@ `50d3ee6595`, dev opt-level 1). This re-homes pins whose rows have
closed:
- the bar's `Interval` refusals. The design ruling on
  `a-chart-line-enclosed-wider-than-the-touch-at-interval-cuts-the-cell-at-a-reflex-corner`
  (2026-12-06) said to re-pin them "to the grid-off-line class when this
  row closes", and it closes now with no such row filed;
- the notched half donut's unmirrored `Interval` refusals, whose test
  doc names the closed clip-end row
  `a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it`.

**Witnesses**, at `Interval`, at the default ε, 1e-6 and 1e-12, pinned
refusing in `crates/sweep/tests/a_reflex_corner_on_a_cells_side.rs`:
- the bar on the donut's meridian plane, `T ∪ P` and `T − P` in all
  five poses (`the_bar_on_the_meridian_plane_at_interval`, :458). They
  refuse `Uncertified { Departure }` on torus `4v1` against plane
  `10v1` or `6v5` across `17v1` (mirrored: `15v1`);
- the notched half donut's `T − P` in every pose but the mirrored
  (`the_notched_half_donut_is_embedded_at_f64`, :535), on torus `4v1`
  against plane `7v5` across `18v1`.

**Traced.** The pair is split to the depth floor at a torus cell beside
the reflex corner, whose side lies a rounding off the corner's line:
- the bar's `v ∈ (1.5707843425701333, 1.5707963267950389)`, its high
  side 1.42e-13 past `π/2`;
- the notched's `u` side 3.5 ulps past `π/2`, `v` side 4.6e-14 past it.

That torus cell is unpresented, `Local(None)` at `sides_are_the_faces`
(`crates/topo/src/injective.rs:5761`). The plane partner is presented
as a curve read past the shared edge, and run on along the next edge
for the bar (`past: Some`, `run: Some`).

The torus carrier would part them. The curve's value under it reads
zero at the band (`ψ` within ±3.4e-12 against `1e-9`), and it departs
at sine `1.0`. But `sign_on`'s `Zero::Curve` arm reads no past curve
without a partner presentation to read it against (`:17295`:
`past_read(p, None)` is false), and no run-on curve under a carrier
(`:17311`: `run.is_none()`). The torus is unpresented, so there is no
such partner. No other separator is offered.

So two readings stack. Either one alone would part the pair:
1. a torus cell a rounding off its reflex corner's line has no
   presentation;
2. the carrier arm does not read a plane curve that runs past its shared
   edge.

The second is EMBED's arm (`past_read`'s argument, `sign_on`'s docs),
and whether a carrier may read a past curve at all is a design question
for the pair that takes this row. Not traced: which of the two the bar
needs in each pose, beyond the one floor cell per body above.

**Reproducer:** `TMP_B=1 TMP_BAR=1 <sweep all> --exact a_reflex_corner_on_a_cells_side::tmp_probe_interval_verdicts --nocapture`
on the measurement branch (about 2 min); for the notched,
`TMP_B=1 <sweep all> a_reflex_corner_on_a_cells_side::the_notched_half_donut_is_embedded_at_f64 --nocapture`.
