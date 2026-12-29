---
id: radical-forms-cancel-at-unequal-radii-beyond-the-circle-pair
kind: issue
title: The textbook radical foot and half-chord still cancel at unequal radii in the parallel-cylinder rulings, the sphere-pair cut plane and rim_wedge's line arms
status: open
opened: 2026-12-10
priority: P2
cost: E
---


Found by the review of PR 8883, which moved `rim_wedge::crossings`'
coplanar-circles arm onto `geom_core::Circles`. The same cancellation
(`circle-crossing-closed-forms-cancel-at-unequal-radii`: a difference of
squares near the larger radius's square whose true value is at most the
smaller's) stands at these sites:

- `geom_brep::pair_section::cylinders` `radical_foot` and
  `parallel_rulings` (`crates/geom-brep/src/pair_section/cylinders.rs`,
  ~:845 and ~:858): `x = (d² + r₁² − r₂²)/2d`, `h² = r₁² − x²`. The
  review measured parallel cylinders of radius 100 and 1e-4 putting
  their rulings about 1e-8 off. `Circles::new(d, r₁, r₂)` with its
  `radical` and `half_chord_squared` is the one home.
- `crates/topo/src/boolean/ops/interior_cuts.rs` (~:340), the sphere
  pair's radical plane: `t = (d² + r² − r_p²)/2d²` along the centre line.
  The foot is `Circles`' `radical() / d`.
- `rim_wedge::crossings`, the line arms (`crates/topo/src/rim_wedge.rs`):
  the circle edge against a coplanar locus line (~:1192,
  `half = √(re² − h²)`, which `(re − h)(re + h)` reads without
  cancelling) and the segment against the rim in its plane (~:1136-1141,
  the quadratic's `disc = qb² − 4·qa·qc` with `qc = |d|² − r²`).

Each is a candidate or a placed point that a later decision reads, so
the symptom is an escalation or a dropped candidate, not a wrong
verdict.

## Read 2026-12-26 (nothing run)

Two of the three sites still stand:

- `pair_section/cylinders.rs`: `radical_foot` and `parallel_rulings` keep
  both subtracting forms. `parallel_rulings` clamps the square at zero,
  while `Circles::half_chord` does not clamp, so the replacement is
  `half_chord_squared().max(zero).sqrt()` to keep a tangency's two rulings
  coincident.
- `boolean/ops/interior_cuts.rs`: `closing_meridians` keeps
  `t = (d2 + r² − r_p²)/(d2 + d2)`. Its `t` feeds only the point of the
  partner's section plane that the `MeridianSectionOffset` read measures.

The third is gone: `rim_wedge::crossings` has no line arms of its own now.
It reads both curves through `census::meet_or_apart_unlogged`, over
`geom_brep::curve_pair` spans. Whether that reader's own line against a
circle cancels was not looked at. `geom_core::Line2::half_chord` still
reads `(r_sq − side²).sqrt()`; its callers were not looked at either.
