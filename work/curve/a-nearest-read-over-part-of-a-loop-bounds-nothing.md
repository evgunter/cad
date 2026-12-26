---
id: a-nearest-read-over-part-of-a-loop-bounds-nothing
kind: issue
title: NearestOn::over on a Curve3::Periodic bounds nothing: every stretch's radius is infinite, so the search spends its work and answers a lower bound of zero
status: open
opened: 2026-12-25
priority: P4
cost: E
---

Found by inspection in a code-quality scan; not run. **No production
caller reaches it today** (below), so this is a trap in a public door and
not a wrong answer in the product.

## What

`NearestOn::whole` (`crates/geom/src/curves/nearest_on.rs`) reads a
`Curve3::Periodic` as its whole-loop net (`p.whole_loop()`), whose spans
have hulls and enclosed rates. `NearestOn::over`, beside it, passes the
loop through as it is. From there:

- `stretch_hull` (`crates/geom/src/cover.rs`) answers
  `StretchHull::Turns` for it, so `NearestOn::first` reads the stretch's
  radius from `NearestOn::bulge`;
- `bulge` asks `RatedCurve::over`, which is `None` on a periodic loop
  (its doc: such a loop "is read on its base turn"), and answers an
  infinite radius;
- `NearestOn::off` answers 0 for a stretch of infinite radius, and every
  halving's radius is infinite again.

So `nearest` halves until its work runs out, unless its foot is already
within what it was asked for. The answer stays sound (`upper` is a real
foot's distance, `lower` is 0, and `ran_out` says the work was spent), but
the lower bound proves nothing at any cost.

## Who reaches it

The one production call is `within_pieces` in
`crates/step-import/src/stand_off.rs`, where a window is given. Only
`read_back` (`crates/step-import/src/build.rs`) gives one, and the curve it
gives is the printed `EdgeSpec::carrier`. Two of the three production
constructors of an `EdgeSpec` (`crates/step-import/src/entities.rs`:
`edge`, and the sphere's minted meridian) take the carrier through
`geometry::endpoint_params` first, whose `Curve3::Periodic` arm is
`unreachable!` ("the STEP import builds no periodic carrier"), and the
third (`rebuilt_in_surface` in `build.rs`) states a line. The marched
loops the import does meet are built carriers, opened to a clamped net
before they are compared.

## A fix

Have `over` read the loop as a net too: `PeriodicNurbs3::clamped_view`
over the window is a clamped spline in the loop's own parameter, so the
feet need no restating. It refuses a window longer than a period or run
backward, and `over` answers no error, so the edit has to say what such a
window reads (the whole loop, for one a period long or longer). A row
beside the others in `crates/geom/tests/curves/nearest_on.rs`, over a
window across the loop's seam, would pin it.
