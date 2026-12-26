---
id: a-presentations-rate-along-a-cell-reads-the-charts-partials-in-world-coordinates-before-the-separators-gradient
kind: issue
title: The injectivity certificate's speed bounds over a cell (|Φ_w|, the norm shape) and its rates off a curved separator still read the chart's partials enclosed in world coordinates, so they depend on the body's pose; a linear separator's rates on an analytic chart no longer do
status: open
opened: 2026-12-06
priority: P2
cost: M
---

## Finding

Found 2026-12-06 by the sweep of `embed/framed-support` (the unit
`a-curved-cells-support-along-a-direction-loses-its-cancellation-off-the-axes`),
read, not measured.

That unit moved the distance arm's support (`clearance.rs`, `Hull`) off
the shape `⟨S_u enclosed over the cell in world coordinates, n⟩` onto
the cell's cover read in the carrier's frame (`geom::Surface::cover_over`),
whose support dots each frame leg with `n` before any function of the
parameters multiplies it. The same shape
remains in `crates/topo/src/injective.rs`:

- `rect_jet` (an analytic chart's arm: `Surface::jet` at the cell's two
  intervals) gives `Φ_x`, `Φ_y` enclosed component by component in world
  coordinates; `Presented::jet_on` and `Presented::jet` return them, and
  `Presented::leaving` scales one by the side's sign.
- `centred`: `middle + psi.rate(image, fx)·(x − xm) + psi.rate(image, fy)·(y − ym)`,
  the mean-value form with the world-coordinate partials.
- `departure` (`departing(psi.rate(p.whole(), f) / …)`) and the
  departure arm beside `zero_on` (`departs`, the same quotient over
  `p.leaving(s)`): a sign decided on that quotient.

`Psi::rate` spells the separator's side so nothing it does not depend
on is named twice; the chart's side, `v`, arrives already enclosed in
world coordinates. For a linear `ψ` (`n·v`) on a cylinder, cone, sphere
or torus cell, `n·Φ_u` is a combination of `cos u` and `sin u` whose
terms cancel; enclosed per component they do not unless the carrier's
frame lies along the axes, so the rate is wider on a posed body than on
the same body as built, by about the cell's width times `|Φ_u|` along
each axis the frame is off. A departure that certifies as built may
need more splits, or the depth floor, turned or mirrored.

Two more readers of the same `rect_jet` (found by PR 8643's review;
read, not measured):

- `monotone` (called from `clearance.rs`'s distance arm for a cell
  paired with itself): `Φ_u`, `Φ_v` from `rect_jet` over the cell,
  dotted with two directions fixed at the centre (`l1`, `l2`), and the
  least eigenvalue's sign decided at `SELF_INTERSECTION_MONOTONE`. The
  dots are of world-coordinate enclosures, so the least eigenvalue is
  lower on a posed cell than on the same cell as built.
- The norm shape, `speeds(rect_jet(..))` (`[|Φ_u|.hi, |Φ_v|.hi]`), at
  six sites: `present_walls`, `wedge_advances`, `leaving`,
  `leaves_curve`, and `graph_read` twice. Each is an upper bound on a
  speed; a norm of a per-component enclosure is larger on a posed cell
  than as built (the components' widths add in quadrature), so the
  bound is pose-dependent, sound and loose. No dot with a direction, so
  a pattern for `⟨·, n⟩` does not match it.

Not measured: no fixture here is known to refuse on it. The revolved
notch turned and mirrored reads `Embedded` on `embed/framed-support`
without it, except the reading in
`the-mirrored-revolved-notch-at-interval-and-1e-12-is-refused-at-a-departure-between-its-flat-cone-and-a-step-wall`,
which is a departure and is the first place to look.

A fix in the same shape: the chart's partials over a cell read as a
region in the cover (`geom::cover`, beside `Surface::cover_over`'s
rectangle), each frame leg dotted with the direction before the
parameters' functions multiply it, and the rate and speed readers
reading that region's support and reach through its methods.

## The linear separator's rates, read in the carrier's frame (embed/flat-cone-routed, 2026-12-20)

Measured first on `a-turned-flat-cone-on-its-base-is-refused-by-budget-where-as-built-it-holds`:
the root pair's `n·Φ_v` (the disc's plane against the cone) read
`2.5e-8` to a rounding as built and `±0.5646` (`sin 0.6`) turned 0.3
about z, so the turned cone refused on its pair budget.

Now `geom::Surface::jet_along` (`crates/geom/src/surfaces/along.rs`)
reads an analytic chart's first and second partials dotted with a
direction over a cell, each frame leg dotted first and each harmonic's
range read by `ArcWindow::extent`; a spline or approximated chart has
none. In `crates/topo/src/injective.rs` it is read through one door,
`Presented::dotted` (`n·Φ`'s five partials, in the carrier's frame or
else the world jets dotted), by `rates_on` (so `rate_on`, `centred` and
`sign_on`'s departure), by `tied_read` and `plane_side` through
`rate_on`, by `sign_on`'s `Zero::Corner` numerator, by `curving`'s and
`cornered`'s second derivatives, and by `monotone`'s four dots. That
answers this row's rates and `monotone` on an analytic chart. A spline
chart has no frame, so its rates are still read off the world jets and
still depend on its pose.

The route changed from the fix proposed above. The cover encloses a
face's points: a region's support along a direction
(`Arc::harmonic_along`, `support_over`) bounds `x·e` over an arc, not a
partial. Routing the rates through it would have needed a second cover
of the partials beside the first. `jet_along` instead reads each
partial's azimuth harmonic straight off `ArcWindow::extent`, the window
reading the cover's arcs use.

What remains, each sound and pose-dependent, not measured to refuse
anything:
- **The norm shape**: `speeds(rect_jet(..))` at the six sites listed
  above, and the divisors `|Φ_w|` of `sign_on`'s departure and
  `tied_read` and `|Φ_xy|` of the corner's sine. Each is an upper bound
  on a speed, read per world component. `|Φ_w|` is a rigid invariant
  that the frame gives exactly (`|S_v| = 1` on a cone), so a reading
  there would need no direction. The turned flat cone now certifies
  only after 39 splits at 25ε (23 to 52 at 100ε, the width its row asks
  since main's contact reader) where as built it certifies at its root; this
  divisor is the likely cause and was not traced.
- **A lens's straight side's direction**: `rect_jet`'s `Φ_v` over the
  corner's rectangle, handed to `lens_leaves` as `n` and dotted with the
  curve's rate and the tie's direction in `lens_parts`. It is a world
  box consumed as a direction, which varies along the edge, so one
  `jet_along` direction does not answer it.
- **A curved separator's rate** (`Psi::rate` for a cylinder, sphere,
  cone or torus carrier): its gradient at the image box dotted with the
  world-component partials. `jet_along` takes one direction, and a
  curved separator's gradient varies over the cell, so this is not the
  same fix.

## Merged from `a-linear-separators-rate-or-sine-is-still-read-over-the-box-at-four-sites` (2026-12-24)

On a spline chart two sites still read a linear separator over the world box:
`sign_on`'s corner numerator `n·Φ_xy`, and `curving`'s `n·Φ_ww`. No centred
form of a second derivative is read without the third, which the spline jet
does not give. None of this is unsound; it costs splits or a refusal.

Still not taken: whether any refusal of the apex census
(`work/embedcone/the-apex-census-rows-that-still-refuse-read-cells-short-of-or-off-the-apex.md`)
has a last pair that straddles at one of these sites.

## A spline quadrant is presented by an affine map (2026-12-26)

Read, not measured. `rates_on`'s centred form was taken out on 2026-12-20
because no spline face was then presented but in its own chart coordinates,
where the form could not narrow the direct reading. That premise no longer
holds: `line_quadrant_chart` admits a spline, and `quadrant` then presents
the face by `Map::Affine`. Its rates there are the world jets over the
rectangle's chart footprint, dotted with `n`. That is sound. Whether a
centred form would narrow it, and whether any refusal turns on that, was not
asked.
