---
id: a-chart-images-rate-and-enclosure-are-each-spelled-twice-in-geom-brep-and-in-the-injectivity-certificate
kind: issue
title: A chart image's speed (speed.rs, over its own covers) is spelled beside its rate (rate.rs, one box a piece), and speed_bound refuses a rational general row rate_box reads
status: open
opened: 2026-11-24
priority: P2
cost: M
refs: [the-projected-speed-levers-restate-the-projected-frame-box, chord-join-spells-a-harmonic-images-speed-bound-beside-geom-brep]
---

## Finding

A stored chart image's derivative has two spellings in `geom_brep`, and
they differ in tightness, not only in words:

1. **`speed.rs` beside `rate.rs`.** `Pcurve::speed_bound`
   (`pcurve_cache.rs`, `pcurve_cache/speed.rs`) bounds each form's
   unsigned speed, cutting the span into covers of its own:
   `spiric_breaks` (64 pieces and 60 √2-grades toward ρ's least) and the
   projected net's lever-halved parts (`part_stretches`). It also bounds
   a pole-ended projected image (`pole_azimuth_speed`). `Pcurve::rate_box`
   (`pcurve_cache/rate.rs`, `ProjectedImage::rate_box` in
   `projected.rs`) reads one signed box per image piece and refuses a
   pole end (`ThroughSingularSet`). The arc rim's `g′` bounds are now
   one spelling (`rate::iso_arc_g_rate`, read by both). Their refusals
   still differ on one input: end weights of opposite sign give a NaN
   skew, which the speed door refuses (`NonFinite`) while the rate box
   answers `Ok` with a NaN window at `f64`. Positive ends are held only
   by the mint (`joint_weights` reads a NURBS column's weights); a
   hand-stated `IsoArc` can carry any, and main's speed door, whose
   `f64::max` fold skipped the NaN, bounded such an image below its true
   rate until 2026-12-07.
2. **`speed_bound` refuses `RationalGeneral` where `rate_box` reads it.**
   `speed::general_speeds` refuses a general image with varying weights;
   `rate::net2_rate_box` reads it by the quotient rule. The only reader
   that would gain a bound is the mesher's spline arm (`mesh::chords`,
   `Reads::SplineRows`, `no_speed_note`'s `RationalGeneral` note, which
   says no mint produces such a row): `derive_general_image` mints
   polynomial nets, but a stated `General` image (STEP adoption, a
   construction; `merge_faces`' fixture states weights `1, 1/√2, 1`) can
   be rational. No test meshes one.
3. `chord_join.rs`'s `v_var` (HONEJOIN's row
   `chord-join-spells-a-harmonic-images-speed-bound-beside-geom-brep`).

**Band P2**: two spellings that differ in tightness are not one logic
twice until the covers are shared. **The deciding owner is TESSLANE's
chord budget**: `speed_bound`'s one production reader is
`mesh::chords` (`FaceLattice::speeds`, `Side::over`, `Schedule`), which
sizes every chart-lane boundary chord count, and TESSLANE has tuned the
projected and spiric bounds against it (#6943, #8033, #8331). PCERT's
`the-projected-speed-levers-restate-the-projected-frame-box` is the
projected half of the same question.

## Measured: speed_bound read as rate_box's magnitude (2026-12-07)

On `embedchart/speed-rate-one-spelling-measure` (MEASUREMENT ONLY,
`TMP_SPEED=new` switches the spelling, `TMP_SPEED_LOG` logs old, new
and a 512-step sampled speed per ask), `rate_box` lifted to `Interval`
so each end is outward. new/old per axis:

| form | speed/rate rows | mesh budget suite | tour tess-budget |
|---|---|---|---|
| iso line | 1 | 1 | 1 |
| harmonic, arc rim | ≤ 4 ulps looser (outward against attained) | same | same |
| focal section | ulps | 0.59 – 1 (span-restricted `cos E`) | – |
| general (constant weights) | – | 1 − 1e-5 | 0.14 – 2.2e3 (median 0.91) |
| spiric | 1 – 1.4e6 | 1 – 1.63 | – |
| projected conic | 0 – 683, 7 new refusals | 1e-6 – 1.1e7, 1 new refusal | 0.012 – 396 |
| projected net | 0.03 – 8.9e32, 25 new refusals | 3.3 | 0.10 – 1.03 |
| projected line | 0 – 1.15 | – | – |

- geom-brep `speed|rate` rows: 23 of 63 red (tightness pins, new
  refusals at pole ends and nets by an axis, a zero-width net span); no
  domination row red.
- Mesh budget suite (`cargo nextest run -p mesh --features budget
  --profile ci`): 5 more red, among them
  `a_section_through_a_pole_meshes_with_its_seam` refusing
  `SphereTrimShape ThroughPole` (the pole-end refusal), and the pinned
  bytes and k-stream of `route_rows`.
- Tour (1,593 faces): 410,594 → 410,508 triangles (−0.02%), no new
  refusal; heatsink5/7/9 +23% (36 cylinder faces 4 → 6), the teapot
  vessel's sphere faces down to −13% (212 → 185).
- Soundness: over the tour's 5,721 asks neither spelling is ever below
  the sampled speed. A tighter answer is a derivative enclosure over the
  span, so it is sound wherever `rate_box` is.
- **Untraced:** one general image reads `(60, 360)` new against
  `(1.30, 0.16)` old and `(1.24, 0.045)` sampled over `[0.0625, 0.125]`,
  2.2e3× loose; it looks like a sliver stretch from `net_stretches_over`
  at a span ending on knots. Loose, not unsound.

## What a fix needs

A one-spelling that keeps today's chord counts reads `speed_bound` as
the largest `|rate_box|` over speed.rs's own cover, and needs:

1. **The covers kept**: the spiric grade and the projected net's
   lever-halving stay in `speed.rs` (or move beside `rate_box`) and
   `rate_box` is read per part.
2. **`rate_box` gains a pole arm** (`pole_azimuth_speed` as a signed
   box), so a pole-ended image keeps its bound. (Its past-domain refusal
   landed with this row's 2026-12-07 PR.)
3. **The projected per-channel arm accepted as it is**: it reads `u′`
   and `v′` separately, tighter than `|C′|`/lever on some poses and up to
   ~400× looser on a long piece (tour), unless the cover is graded.

Even that moves chord counts both ways (heatsink up, teapot down), so
it is TESSLANE's call on its budget.

## History

Filed 2026-11-24 from `embed/cone-image`'s dual review with three
items, all in the injectivity certificate: `Focal::rate` beside
`speed.rs`, `Harmonic::on` beside `harmonic_span_box`, and `Wall::on`.
Claimed by EMBEDCHART on 2026-12-02 into the unit
`embedchart/chart-image`, which removed the certificate's own spelling
of every chart image: its value and rate read `Pcurve::chart_box` and
`Pcurve::rate_box`, the new rate door. That closed the certificate's
half. On 2026-12-03 the row was rewritten to the residue above, which
lies in `geom_brep` and in `chord_join.rs`, and released to stand
alone.

On 2026-12-07 `embedchart/speed-rate-one-spelling` traced it (the
measure above) and, by the EMBEDCHART orchestrator's decision, did not
move the budget. It landed what kept semantics: `ProjectedImage::rate_box`
refuses `OutsideDomain` for a net asked past its domain (it answered for
the clipped part), and the arc rim's `g′` bounds became one helper,
`rate::iso_arc_g_rate`, bit-identical to the speed door's on every
positive end ratio (a pair of ends of opposite sign, which the speed
door's NaN-skipping fold read below its rate, now refuses `NonFinite`).
The row was re-banded P2 and released.

## Re-measured 2026-12-17 on `bf4bee2c0d` (`embedchart/p2-triage`)

Shape only, not re-measured: two spellings of a chart image's derivative, with no failing case.
