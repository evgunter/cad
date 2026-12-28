---
id: the-largest-gram-eigenvalue-of-a-harmonic-is-spelled-in-three-files
kind: issue
title: The largest Gram eigenvalue of a harmonic's coefficients, (aa+bb)/2 + √(((aa−bb)/2)² + ab²), is spelled in implicit.rs, harmonic.rs and pcurve_cache/speed.rs
status: open
opened: 2026-11-23
priority: P1
cost: M
refs: [7509]
---


Found by CHARTTAIL's review of PR 7509 (`charttail/speed-census`), 2026-11-23.

## What

`sup_t |a·cos t + b·sin t|² = (aa + bb)/2 + √(((aa − bb)/2)² + ab²)` is the larger eigenvalue of the Gram matrix of `(a, b)`. It is written out in three files:

- `crates/geom-brep/src/harmonic.rs`, `harmonic_sup`: generic over `T: Real`, as `(m + (q.powi(2) + a.dot(b).powi(2)).sqrt()).sqrt()`, with the test mutants the harmonic-sup rows refuse.
- `crates/geom-brep/src/implicit.rs`, the conic-torus harmonics (`gram = (aa + bb) * half + (((aa - bb) * half).powi(2) + off.powi(2)).sqrt()`): generic, where `off = a·b·(û·v̂)`.
- `crates/geom-brep/src/pcurve_cache/speed.rs`, `gram_max`: on `Interval`. PR 7509 gave its two spellings there (`carrier_speed`, `pole_azimuth_speed`) one home, but it cannot reach the other two. `speed.rs` is a certification-doors importer with no `Real` in scope, and the other two are lane code over `T`.

## Owed

Give the formula one home that both the lane code and certification arithmetic read. One option is a generic `gram_max<T: Real>(aa, bb, ab)` that `harmonic_sup` and `implicit.rs` call, and that `speed.rs` reaches at `T = Interval`. Whether a certification importer may call a `Real`-generic helper at `Interval` is the certification-doors gate's question (its known gap on lane evaluation at `T = Interval`), and it decides the shape. The harmonic-sup mutants have to keep reaching the production path.

## A generic home exists now (2026-12-06, `embed/cover-gauge`)

`geom::cover::semi_axes(x, y) -> (top, low)` is public and generic over
`T: Real`: the greater semi-axis as `geom::cover`'s `gram_top` reads it
(this formula, under a root), the lesser as `|x × y|` over it. It is the
one reading of the pair in `geom::cover` and in the ellipse gauge
(`geom::cover::EllipseGauge`, which `geom_brep::extent` reads). It takes
the two vectors, so `harmonic_sup` (which holds `a` and `b`) can call it
as it stands; `implicit.rs`'s `off = a·b·(û·v̂)` is a scaled dot, not two
vectors in hand, and would need the scalar form. `speed.rs`'s `gram_max`
was left apart for the question this row names: it is certification
arithmetic in a certification-doors importer, where `sqrt` resolves to
the door that refuses a radicand that may be negative, and a lane helper
at `T = Interval` is the gate's KNOWN GAP 6.

## The shared reading, after review (2026-12-06, PR 8493)

`harmonic_sup(a, b)` is `geom::cover::semi_axes(a, b).0` to the letter,
the greatest semi-axis read through `geom::cover`'s `gram_top`. After the
review `semi_axes` is `pub(crate)`: no reader outside `geom` takes it on
main, so making it public is this row's step, with its reader. It now
lives in `geom::cover`, a consumer of the reading; where the one home
should live (`geom-core` beside the scalar, or `geom`) is this row's
question too. The greatest is still spelled in `harmonic.rs`,
`implicit.rs`, `speed.rs` and `cover.rs` (`gram_top`).

## Read 2026-12-26 (nothing run)

- `crates/geom-brep/src/implicit.rs` no longer spells the formula: it has no
  `gram`, `harmonic_sup` or `off.powi` text. The scalar-form question this row
  raises for that site is moot there.
- Three spellings are left: `harmonic_sup` (`geom-brep/src/harmonic.rs`,
  rooted), `gram_top` (`geom/src/cover.rs`, rooted, private) and `gram_max`
  (`pcurve_cache/speed.rs`, `Interval`, unrooted). The first two are the same
  expression over `T: Real`, apart from `/ two` against `* half`.
- `gram_top` already takes scalars `(xx, yy, xy)`, and `harmonic_sup` forms
  exactly those from `a` and `b`, below its test mutant hook. So it can call
  `gram_top` after the hook and keep the mutants' path.
- Next step: that one merge. `speed.rs` stays with the certification-doors
  question.
