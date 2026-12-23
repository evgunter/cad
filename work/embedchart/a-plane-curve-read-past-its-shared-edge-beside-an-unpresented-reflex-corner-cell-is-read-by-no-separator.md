---
id: a-plane-curve-read-past-its-shared-edge-beside-an-unpresented-reflex-corner-cell-is-read-by-no-separator
kind: issue
title: A torus face whose outer loop closes in the chart is bounded on a periodic axis its hull spans less than a turn of, so the bar's band is clipped to its parallel and its Interval ops are embedded
status: closed
closed: 2026-12-15
pr: 9356
branch: embedchart/band-extent
opened: 2026-12-14
priority: P2
cost: M
---



## Closed (2026-12-15, lane `embedchart/band-extent`)

F1 in its narrow form, as reconciled from `embedchart/design-band-extent-1`
and `-2`, both of which rejected F2. The bar's torus bands are seamed, so
their outer loop closes in the chart (`Boundary::closes`), and `face_extent`
(`crates/topo/src/injective.rs`) now bounds such a face on a periodic axis
that its hull spans less than a turn of. `sheets` places the bound as it
places any periodic one: on the copy the cell meets, `Missed` where the cell
meets none, `Local` where it meets two. The axis the seam's hull spans a turn
of stays free. Soundness rests on the region invariant `Known` already rests
on: the face is the lift's bounded side, so every copy holds the face's other
copies. `lines_within` checks the bound against every parallel's face side.
`Extent::{Known, Wraps}` is now one value, `Known([Option<(f64, f64)>; 2])`,
with one placement loop in `sheets`.

- **The bar at `Interval`**: all twenty op × pose bodies are `Embedded` at
  the default ε and at 1e-6. At 1e-12 the mirrored `T ∪ P` and `T − P` still
  refuse across `15v1`, at a different cell. It is the torus cell beside the
  notch's reflex corner `13v1` on `u = 2π`, `Local(None)` at
  `sides_are_the_faces`, and the carrier's `ψ` there is `±6.23e-12` against
  the band zero `1e-12`. That is EMBED's
  `the-torus-carriers-value-on-a-planes-shared-curve-is-enclosed-past-the-band-at-1e-12`,
  which now names this witness; the pin's doc names that row.
- **The general form** (a seamless band, decided by the rims' winding sign)
  is filed P3:
  `a-seamless-torus-bands-periodic-extent-is-not-read-so-a-cell-past-its-rim-is-read-by-the-raw-cell`.
- Rows, mutants and moved verdicts: PR body.

## Finding (traced 2026-12-14, lane `embedchart/plane-curve-past-reflex`)

The id is the row's first reading; the cause traced since is below, and
the earlier finding is kept under it as evidence. Measured on main
`adb627477f`, probes on `embedchart/plane-curve-past-reflex-measure`
(`TMP_CC`, `TMP_SITE`, `TMP_PL`, `TMP_LOC`), dev opt-level 1.

**No reflex corner is involved.** The floor cell of every bar row (`T ∪ P`
and `T − P`, five poses, pinned at every ε and traced at the default ε)
is the torus face `4v1`'s
`u ∈ (9.424777960769378, 9.424779458797492)`,
`v ∈ (1.5707843425701333, 1.5707963267950389)`, at vertex `7v1`
`(π, π/2)`. In `T ∪ P` the torus is two faces split along the parallel
edge `4v1` at `v = π/2`; face `4v1` is the band below it. At `7v1` its
edges are the shared meridian `17v1` (`u = π`, `v ∈ [0.41, π/2]`, face
side `u < π`) and the parallel `4v1` (`u ∈ [0, π]`, face below):
a convex corner (`corner_cut`'s reflex test rejects it). The meridian's
continuation above the parallel, `16v1`, is the other torus face's, and
is the edge the plane's curve runs on along (`run: Some(16v1)`).

**The cell holds none of the face, and is read by nothing.**
- The meridian's line, wrapped to `[9.424777960769378, 9.424777960769381]`,
  has the cell on its non-face side within the touch (`few_ulps(3π)` is
  `1.67e-14`), so it is `outside`; the parallel's edge meets the cell's
  `u` span only at its end, so nothing is `inside`, and the cell is
  asked of `vacuous` (`crates/topo/src/injective.rs`, `present_chart_in`'s
  `!inside && !outside.is_empty()` arm).
- `vacuous` needs the touching edge, run on past its corners, to cover
  the cell's whole side. `17v1` run on past `7v1` reaches the parallel's
  far bound, `π/2 + 1.1e-14`; the cell's side runs to `π/2 + 1.42e-13`
  (inward by `few_ulps`, `2.8e-15`). Not covered: `Local(None)`.
- The face's reach is right: `Local::of` keeps exactly `4v1` and `17v1`
  and clears nothing whose end it keeps. The strip past the parallel is
  bounded by no edge of this face.
- The rectangle is not clipped to the band: the face's chart extent is
  `u ∈ [0, 2π]`, `v ∈ [−π/2, π/2]` (printed, `TMP_PL`), which wraps `u`,
  so `face_extent` reads it as `Extent::Wraps` with no bound on either
  axis (`v` is periodic too), the sheet is `Free` on both (printed), and
  `vacuous` reads the raw cell. The grid's side at `π/2 + 1.42e-13` is the window's dyadic grid,
  not the slack; no depth moves it.

The plane partner is presented (a curve read past `7v1` and run on along
`16v1`), and the torus carrier reads it zero and departing in every row
(`ψ` within ±6e-13 to ±4.7e-12 against `1e-9`, sine `1.0 ± 3e-5`), but
`sign_on`'s `Zero::Curve` arm reads neither a past nor a run-on curve.
That reading stays closed (orchestrator, 2026-12-14): no witness needs it.
Presented as `Vacuous`, the torus would certify the pair first.

**Two fixes, neither built.** Both change a reading stated in
`injective.rs`'s own docs and carry soundness, so they are weighed
before they are built.
- **F1 (recommended): read the band's `v` extent where its face wraps
  `u` alone.** `face_extent` would keep the boundary's `v` hull as a
  sheet on `v` for an extent that wraps one periodic axis and not the
  other, so the rectangle is clipped to `v ≤ π/2` plus the slack and
  `17v1`'s run-on covers it. The question it must answer: a band on a
  periodic `v` lies on one side of its hull or the other (its
  complement band has the same hull), so the side is decided by the
  lines' face sides, not by the hull. It changes `face_extent`'s "a line
  held on the periodic axis of an extent that wraps is not read".
- **F2: let `vacuous` accept a touching edge covering part of the side**,
  more than the touch, where the cell's interior holds no near boundary,
  as here. It changes `vacuous`'s "covers the cell's whole side", which
  guards a face coming round an edge's end at a vertex on the cell's
  side: at a reflex vertex there the face does, so F2 needs a convexity
  reading at every edge end on the side, which `vacuous` reads nowhere
  now.

**The notched half donut's unmirrored `T − P` is not this row's.** Its
floor cell (`u ∈ (1.5707948287667843, 1.5707963267948974)`,
`v ∈ (1.5707903346824896, 1.5707963267949423)`, at the convex vertex
`10v1`) is EMBEDSMOOTH's
`the-reach-reads-a-joints-enclosure-and-the-touch-its-held-value-so-ks-tie-is-open-again`,
annotated there with the numbers; its pin doc is re-pointed there.

**Pins**: `a_reflex_corner_on_a_cells_side.rs`'s
`the_bar_on_the_meridian_plane_at_interval` (its doc names this row);
the pins do not move.

## Earlier finding (2026-12-14, from `embedchart/after-torus-carrier`)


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
