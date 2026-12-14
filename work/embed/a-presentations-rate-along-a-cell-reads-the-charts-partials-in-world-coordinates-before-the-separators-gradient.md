---
id: a-presentations-rate-along-a-cell-reads-the-charts-partials-in-world-coordinates-before-the-separators-gradient
kind: issue
title: The injectivity certificate's rates over a cell (the departure's leaving rate and the centred form of a separator) dot the separator's gradient with the chart's partials enclosed over the cell in world coordinates, so they depend on the body's pose
status: open
opened: 2026-12-06
priority: P2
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
