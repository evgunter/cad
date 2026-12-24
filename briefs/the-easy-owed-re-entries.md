# Unit: the easy ones of the `f64` numbers that still enter a scalar with a zero tangent

Parent row (P1): `work/scalar/from-computed-claims-a-zero-tangent-at-a-dual.md`, whose end state is Ev's (PR 9223): "either that parameter is some quantized thing where the derivative really is 0 … or it should not have fake zeros in the first place". Its children close it. This unit takes the ones marked easy, and some sites of a larger one. Rule: `crates/geom-core/README.md` DL5.2, its table and the paragraphs after it. Common brief: `briefs/implementer-common.md`. Branch `scalar/the-easy-owed-re-entries` from `origin/main`.

Each site is marked in the code, `// from_computed: owed(<row>) — …` or `// from_f64: owed(<row>) — …` (`scripts/gates/from-computed-sites.sh` and its twin hold the marks). A site is done when its mark is gone and what stands there is right at `f64`, `Interval`, `Sym` and a dual.

## The sites

1. `a-periodic-views-whole-turn-shift-is-a-count-of-its-period`: `geom/src/curves/periodic_nurbs.rs`, `restated` and `reduced`. **First, since it is the one that is wrong today**: the shifted knots of a returned curve carry none of the period's tangent. The shift is a count times the period that the curve holds at `T`.
2. `a-straight-chart-images-span-box-has-no-tangent-at-a-dual`: `pcurve_cache.rs` `harmonic_span_box`. No mark, but the same harm: a tangent that is no number, on every straight side of a torus or cylinder wall.
3. `constants-spelled-through-from-computed`: `winds.rs` `lift`, `props/curved.rs` `sphere_region_cover`, `azimuth.rs` `about_middle`, `ruling.rs` `coverage`.
4. `bounds-re-enter-t-through-from-computed-with-no-row`: `ruling.rs` `form_ceiling`, `chart_singularity.rs`, `closed_bound.rs`, `cover.rs` `PeriodicChartWindow::finish`.
5. `f64-data-left-lifted-when-the-built-at-t-unit-closed`: `skin.rs` (two), `rigid_motion.rs` `squared_as_stated`, `basis.rs`, `knots.rs`, `lift.rs`, `edge_nurbs.rs` `on_carrier_domain`, `pcurve_cache.rs` `own_interval`, `line_patch.rs` `gradient_boxes`, `spline_incidence.rs` `Net::of`, `test_support_fixtures.rs`.
6. `mint.rs` `computed_foot`, the parent's own.

**For each, ask first why it is as it is** (`git log -S`, the row, its closed neighbours), and then which of DL5.2's kinds it is: a bound (decides at `f64`), a place, data (built at `T`), a constant, or a solved value. Not every mark ends in a changed line. Where a number truly does not move with the inputs, it enters by the door that says so, and the reason stands there.

- **What moves at `f64` is counted**, bits included. A bit moved with a reason is fine. A verdict moved is a stop: tell me first.
- **At a dual**, a row that would have caught it: the tangent against a difference quotient, on a real curve or body, for 1 and 2 and for whatever else a dual reaches.
- **At `Interval`**, data built at `T` can be wider than a point. Where that widens a floor or a bound near the band, measure it before you choose, and leave the site with what you found where it costs a reading.
- A site that turns out to need a design stays: write why on its row, and go on.

## Not in it

- `topo/src/spline_trim.rs` (three marks): `scalar/a-spline-faces-side-is-read-at-a-point` rebuilds that file.
- `ruling.rs`: PR 10672 (`scalar/a-floor-is-not-a-cap`) edits it and merges soon. Take its two sites last, on a main that has it.
- The other children: places held at `T`, lever arms, projected hull bounds, volume brackets, and the bare door's own rows.

One PR, or two if the first two sites are ready well before the rest: they are the ones worth having early. Say in the body, for each mark, what it was and what it is now. Say on each row what is left, and which rows have nothing left. Letter M, tier SINGLE.
