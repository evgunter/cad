---
id: a-structural-zero-is-read-off-an-intervals-bounds-with-its-decoration-unasked
kind: issue
title: A structural zero is read off an interval's bounds with its decoration unasked: an uncertified [0, 0] passes plain_constant, structure_bracket and every exact-zero reader built on them
status: closed
opened: 2026-12-06
priority: P3
cost: M
design: true
closed: 2026-12-22
---


Found by EMBED's joint-lift unit (PR 8362, branch `embed/joint-lift`)
and both of its reviewers; moved here from that unit's branch, where it
was one reader's fix, at the EMBED orchestrator's ruling (2026-12-06). Latent: measured, no
stored row reaches it (below).

## Finding

An `Interval` `[0, 0]` whose decoration is below `Def`
(`Interval::is_certified` false) is the enclosure of another expression
than the one asked for: some operand left its domain and the backend
clamped. It says nothing about the coefficient it stands for. Witness:
`Interval::from_bounds(-1.0, 0.0).sqrt()` is `[0, 0]`, decoration `Trv`,
not poison (`is_poison` reads NaI or empty only).

Every reader of "this coefficient is zero by structure" reads the
bounds alone:

- `SpanLocate::plain_constant` at `Interval` is `point_value`, the bounds
  (`crates/geom-core/src/interval.rs`), so
  `geom_brep::Pcurve::coordinate_line` holds a constant channel whose
  `cos` term is that witness;
- `SpanLocate::structure_bracket` is `point_value` behind a `!is_poison`
  (`crates/geom-core/src/spline/locate.rs`, `interval.rs`), read by
  `geom_brep::Pcurve::stretched` and by `topo::cover`'s `zero`
  (`cover.rs` ~1585);
- `topo::chart_region::exact_zero` (`lo == hi == 0`), read by
  `pcurve_entry`'s harmonic arm;
- `topo::link` (~4178);
- `topo::clearance::monotone_axes` through `injective::exactly`, which
  does ask `is_certified` (the one reader that does);
- `geom::curves` (~241, `same_content`) and
  `geom_core::spline::weights::Weights::constant` (~95), over
  `plain_constant`.

Nor are the held value and the rate asked: `coordinate_line` reads
the constant channel's `c` and the moving channel's rate as they stand,
so an image whose held `c` is `0.75 + [0, 0]` uncertified holds a line,
the uncertified enclosure its value (probe
`review_probe_a_dual_zero_with_an_uncertified_derivative`, geom-brep
`tests/an_iso_image_holds_its_line.rs`, on
`embed/joint-lift-review-a83f5a` @ `159e9fe0f4`).

At `Dual<Interval>` `plain_constant` reads the derivative's zero, then
the value's, each by its bounds (`crates/geom-core/src/dual.rs`), so an
uncertified `[0, 0]` in either part passes. `Sym`'s answer is pinned by
no row.

## Measured

A probe at `PcurveCache::certify` over the topo, sweep, mesh and
editor-core fast sets, the sweep injectivity suite file and the tour's
85 stops: 0 of 227,058 harmonic rows certified has a coefficient that is
a plain-constant zero but uncertified. `certify` is not the only door
that makes a stored row (`stretched`, `mirrored_v`, `restated`,
`certify_fitted`, `certify_general`, `certify_projected` were not
probed).

## The pin the unit deleted (to restore with a fix)

```rust
// geom-brep tests/an_iso_image_holds_its_line.rs
let uncertified = Interval::from_bounds(-1.0, 0.0).sqrt();
assert!(uncertified.lo() == 0.0 && uncertified.hi() == 0.0 && !uncertified.is_certified());
let image = Pcurve::Harmonic {
    u: Channel::Angle { phase: Interval::from_f64(0.5), winding: 1 },
    v: Channel::Free { c: Interval::from_f64(0.75), a: uncertified,
                       b: Interval::zero(), l: Interval::zero() },
};
assert!(image.coordinate_line().is_none(), "a zero that is not certified holds no line");
```

The unit's fix was `&& !x.is_uncertified()` in `coordinate_line`, with a
new required `Real::is_uncertified`; both reviewers read it as a third
"is this certified" beside `Interval::is_certified` and
`CertifiedEnclosure::certified_bracket`, at one reader of seven.

## What a fix needs (a design choice)

Where the requirement lives: both reviewers point at
`SpanLocate::plain_constant`, whose own doc already calls `None` the
conservative answer for a value carrying more than its value; an
uncertified enclosure carries a domain violation. Then every reader
above inherits it, and `structure_bracket` is read for the same.

## Closed 2026-12-22

`point_value`, `plain_constant` and `structure_positive` answer for a value that certifies and for no other at `Interval` and over it, so every reader built on them asks. The pin is back in `crates/geom-brep/tests/an_iso_image_holds_its_line.rs`.
