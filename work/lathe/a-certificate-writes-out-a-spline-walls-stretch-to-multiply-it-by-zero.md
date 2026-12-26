---
id: a-certificate-writes-out-a-spline-walls-stretch-to-multiply-it-by-zero
kind: issue
title: A certificate writes a spline wall's stretch bound out in full to multiply it by a slack of zero, so a loft at a symbol takes minutes
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-25
---

Found by LATHE's `lathe/quotient-degree` lane, looking for why `loft_body` takes
minutes at `Sym<f64>` on `lathe/loft-exact-wall`, where a lofted arc is one
wall. Main pays it too.

## The cause

A row's certificate multiplies its parameter slacks by the chart's sup speed,
`NurbsSurface::stretch_sup`, held in `T` as `SupSpeed<T>`. At `Sym` the
identity test builds that bound's expression, a norm for each coefficient of
each piece of the wall, though the slack beside it is zero or a rounding. DL5.2
(`crates/geom-core/README.md`) says that a bound never becomes a `T`.

The readers are check 4's iso envelopes and the decisions before them in
`crates/geom-brep/src/pcurve_cache.rs` (`side_of`, `seam_envelope`,
`iso_arc_envelope`), and the joint gap in
`crates/topo/src/pcurves/decision.rs` (`spline_gap_closes`).

## What it costs

Release, seconds of `loft_body` at `Sym<f64>`: a square whose right side is an
arc, lofted to another, the lower bulge the symbol, budget 4096 terms and
degree 128. One run each; "one number" is an experiment that held the stretch
as an unknown of its own, and no design.

| bulges | main | main, one number | one wall an arc | the same, one number |
|---|---|---|---|---|
| 1.0, 0.9 | 6.3 | 5.3 | 184 | 8.3 |
| 2.0, 1.0 | 15.5 | 11.0 | 185 | 19.4 |
| 3.0, 2.9 | 66.8 | 2.7 | | 64 |

The counts of proofs and of numeric answers were the same with it as without,
on every pair measured. With the retry ladder that a drive installs, 1.0/0.9 as
one wall went from 381 to 17.6. By operation at 1.0/0.9 (184 s): the norms'
squares 121, sums 42, products 13, quotients 3. `Sym<Interval>` was not
measured.

A rule that skips a product with a zero factor does not cure it. At 2.0/1.0 one
slack is `1/(3·2⁵³)`, the knot ⅓ rounded to `f64`.

## What SCALAR's units leave

PR 10934 gives a bound that takes part in arithmetic a type, `Held<T>`, and
PR 10923 makes `PcurveCertificate::envelope` an `f64`, computed in it where a
hull's bound goes in. PR 10923 enters the iso envelopes whole, as a reading, on
the ground that no bound is in them. One is: the stretch. **This row is that
piece**, and LATHE builds it on top of PR 10923, to land after it.

- `stretch_sup`'s upper end goes into the two iso envelopes as a held bound.
- The decisions that only meter a slack take the sup rate as an `f64`, through
  one door beside `Margin::metered_sup`.

## Done when

- No spline chart's stretch is a `T` in a certificate or in a decision on one.
- A stretch that is no finite number refuses, also beside a slack of zero.
- The verdicts at `f64` are main's, or each that moves is listed.
- No body over a parameter box is lost.
- The bodies above are timed again, with 3.0/2.9 held by a row.

## Built, 2026-12-25 (PR 11061)

A spline chart's sup stretch is read by its two ends over the box
(`SupSpeedEnds`). The iso envelopes take the upper end as a held bound, and
the metering decisions read both (`Margin::metered_sup_between`), so a gap
that one member closes and another does not is open over their box. On main's loft, seconds at `Sym<f64>`, before and
after: 1.0/0.9 5.4 and 5.0, 2.0/1.0 12.4 and 9.0, 3.0/2.9 55.2 and 2.4. At
`Sym<Interval>` a straight loft went from 4.6 to 0.56. At points no decision
moved by a bit, and over enclosures no sign moved.

`Period::decide` still takes the stretch in `T` for a closed net's marks: a
margin there is half a period from zero, so no expression is built.
