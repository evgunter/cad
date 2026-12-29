---
id: harmonic-range-and-harmonic-span-box-are-two-ranges-of-one-harmonic
kind: issue
title: harmonic_range and harmonic_span_box are two ranges of one harmonic over a span in one module tree
status: open
opened: 2026-11-14
priority: P2
cost: M
---

Filed by TESSLANE's `one-chord-rule-over-each-boundary-images-speed-bound`,
whose fix pass found it. Not scheduled.

## What

`pcurve_cache::speed::harmonic_range` (read by
`mesh::sizing::sphere_face_widest_cos` and by the projected conic's lever
arms) is the range of `c + a·cos t + b·sin t` over `[t₀, t₁]`: its ends,
and `c ± √(a² + b²)` where the span may hold an extremum's phase
(`geom::periodic_window_may_hold`). `pcurve_cache::harmonic_span_box`
encloses the same function per channel with a chord-dip charge
(`implicit::chord_dip_charge`) instead of the phase test. Two ranges of
one harmonic over a span, in one module tree, with different rounding
and different tightness.

## Fix

One range, read by both, or a statement of what each needs that the
other does not give.

## 2026-11-14 — a third reading, and the interval helpers (from the chord rule's second review)

`pcurve_cache::speed::harmonic_enclosure` is a third range of the same harmonic: `harmonic_range`'s reading with each value enclosed in interval arithmetic (the ends through `props::taylor::trig_range`), read by the projected conic's lever arms. `mesh::sizing::sphere_face_widest_cos` still reads the plain `f64` `harmonic_range`. Beside them, `speed.rs`' private interval helpers `dot`, `hyp`, `root_down` and `root_up` sit beside `patch_bound.rs`' interval `dot` (a method on its vector type): the same vector arithmetic in two places.

## 2026-12-06 — the range in `geom` the cover reads, and a fourth in `geom-brep` (EMBED, PR 8643)

PR 8643 dropped its own spelling of this range (`sinusoid`, an identity
about the phase of `(p, q)`) and reads the one in `geom`:
`geom::curves::boxes::ArcWindow::extent(c, p, q)`, the range of
`c + p·cos t + q·sin t` over the window, comparison-free at any scalar
(an enclosure at `Interval`), with the crest's test
`ArcWindow::at_crest`. Every cover arm that reads a harmonic reads
it (`Arc::support`, the torus patch's support, `Conic`'s `Height::extent`;
`offset_extent` for an ellipse held on its arc). In `geom-brep`, beside
the three above, `pcurve_cache::rate::trig_range(a, b, t0, t1)` is a
fourth range of the same harmonic (`props::taylor::trig_range` is the
range of `sin` and `cos` alone, a different question). So the one range
owed here has a candidate home already: `ArcWindow::extent`, read by
`harmonic_range`, `harmonic_enclosure`, `harmonic_span_box` and
`rate::trig_range`, or each says what it needs that `extent` does not
give. Priced as before (not re-measured): four implementations of one
logic across two crates.

## Read 2026-12-26 (nothing run)

`rate::trig_range` (`crates/geom-brep/src/pcurve_cache/rate.rs`) is not an
implementation of its own: it calls `harmonic_span_box` with a zero centre
and a zero linear part and returns that box's `u` pair, and `harmonic_rate`
beside it does the same for the derivative. So the implementations left are
`harmonic_span_box` (through `coefficient_span`), `harmonic_range`,
`harmonic_enclosure` and `ArcWindow::extent`; the middle two share one
crest test, `harmonic_extremes`.

What `harmonic_span_box` gives that the range of `c + a·cos t + b·sin t`
does not: a linear coefficient (`l·t`, summed as a separate box), and a
channel whose `a` and `b` are zero in value read without a root, so that it
keeps a tangent (`coefficient_span`'s docs say why). Its docs also claim
restriction-monotone boxes, pinned by `tests/chart_box_span.rs`. A move
onto `ArcWindow::extent` has to keep those three.

## 2026-12-28 — a reading over the middle of the run, and why its crest test is another (BOXFINISH, PR 11963)

`curve_face::carrier_distance::at_the_crests` reads the greatest and least of the same wave over a conic's run on a plane.
`ArcWindow::extent` and `conic.rs`' `offset_extent` have the same two candidates, crest and end. What it needs and they do not give:

- **The choice between crest and end by half angles.** `ArcWindow`'s test compares the cosines of whole angles. On a run far shorter
  than the radius those agree to the last digit, and the crest is then placed to a rounding of the radius and not of the run. Off a
  far-centred arc that is more than the band: of 20,000 drawn arcs of radii 1e2 to 1e9 the plain differences misread 67 at ε 1e-9.
- **Its height over the run's middle, and not over the centre**, which carries the radius's digits too.
- **A hold on the hull** over a box in which the plane tilts through level.

The better test belongs in `geom`, where `ArcWindow` could take it. Not measured: whether any reader of `ArcWindow` meets an arc
short enough beside its radius for it to matter.
