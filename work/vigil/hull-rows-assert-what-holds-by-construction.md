---
id: hull-rows-assert-what-holds-by-construction
kind: issue
title: Three spline hull assertions hold by construction: a refinement row that refines nothing, a disjunction its neighbour implies, and a span hull never asked to be certified
status: open
opened: 2026-12-25
priority: P3
cost: E
---


## Finding

Three assertions on the spline hull bounds cannot fail for the reason they
name.

1. `crates/geom-core/tests/spline_hull.rs:304`
   `refinement_tightens_the_bound` refines nothing. It builds
   `random_kv(&mut rng, degree, 0)`, a vector with no interior knot and so
   one span, whose window is every control coefficient. It then asserts
   that the tightest span hull is no wider than the domain hull, which is
   the hull of the same coefficients. No knot is inserted. The comment's
   claim, that inserting knots only shrinks the hull, is not tested here,
   and interior knots alone would not test it: a span's hull is over a
   subset of the coefficients, whatever insertion does.
2. `crates/geom-core/tests/review_m5_pr2_scratch_hull.rs:74`
   `near_collapse_weights_never_escape_the_hull` asserts `over <= 64.0`
   and, straight after, `domain.contains(v) || over <= 64.0`. The second is
   implied by the first. `over` is measured against the span hull `b`
   alone, so a sample outside the domain hull is never caught.
3. The same test, and `rational_bounds_contain_every_sample_under_adversarial_weights`
   (`spline_hull.rs:176`), assert that the domain hull is certified and
   never ask it of the span hull. The overshoot is a chain of `f64::max`
   ending in `.max(0.0)`, so a span hull whose ends are NaN or infinite
   scores no overshoot. A `hull_rational` on a span that refused every
   positive weight would pass both. `span_and_domain_bounds_contain_every_sample`
   asserts `b.is_certified()` and does not have the gap.

## What closing it takes

1. Insert knots through the crate's own refinement and compare the refined
   domain hull with the coarse one, with an allowance for the outward
   rounding of the refined coefficients.
2. Measure a second overshoot against `domain`, as `spline_hull.rs` does
   with `overshoot_ulps(domain, v)`.
3. Assert `b.is_certified()` in both.

## Not verified

Read, not run. No planted fault was tried.
