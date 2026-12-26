---
id: a-linear-separators-rate-or-sine-is-still-read-over-the-box-at-four-sites
kind: issue
title: On a spline chart, two sites in topo::injective (the corner's mixed sine and the second-order curving) still read a linear separator over the interval box; the other two of the four now read through rates_on
status: closed
opened: 2026-12-09
closed: 2026-12-24
priority: P3
cost: M
---

## Finding

Filed by lane `embedcone/apex-planes` (2026-12-09, PR 8840). That PR
reads a linear separator's rate along a chart axis through
`rates_on` (`crates/topo/src/injective.rs`): `Psi::rate` over the
image's box, met with the mean-value form of `n·Φ_w` about the
rectangle's middle. Over a box `n·Φ_w` reads each component of `Φ_w`
apart, so where it is the small difference of large parts (a cone's
ruling against a plane through its apex near a graze) the box straddles
zero while the centred form decides it.

Four other sites still read a linear `ψ`'s rate or sine over the box
alone:
- `tied_read`: the tied side's departure,
  `departing(psi.rate(p.whole(), f) / …)`;
- `plane_side`: a plane's own side departure,
  `departing(psi.rate(q.whole(), q.leaving(*s)))`;
- `sign_on`'s `Zero::Corner` arm: the mixed-derivative sine
  `n.dot(fxy) / (n.norm() * fxy.norm())`;
- `curving`: the second-order reading's rates.

None of them is unsound: PR 8840's review checked 19.9M `rates_on`
calls against sampled truth, and the box reading each site keeps
encloses what the centred form encloses. This is a liveness question
only: where these sites straddle on a cell the centred form would
decide, the walk refuses or descends further.

## What is needed

Measure, on the apex census (the row
`work/embedcone/the-apex-census-rows-that-still-refuse-read-cells-short-of-or-off-the-apex.md`),
whether any refusal's last pair straddles at one of these sites where
`rates_on` would decide; read those that do through it.

## Two of the four answered, and the analytic charts of all four (embed/flat-cone-routed, 2026-12-20)

A linear separator's partials over an analytic cell (plane, cylinder,
cone, sphere, torus, spindle) are now read in the carrier's frame,
`geom::Surface::jet_along` (`crates/geom/src/surfaces/along.rs`), each
frame leg dotted with `n` before a function of the parameters multiplies
it. In `crates/topo/src/injective.rs`:
- `tied_read` and `plane_side` read their rate through `rate_on`, so
  through the carrier's frame on an analytic chart. Answered there. On a
  spline chart `rate_on` reads the world jets dotted, as the box did:
  the centred form it met them with there is gone. A spline face is
  presented in its own chart coordinates (so it was on 2026-12-20; a
  spline quadrant is now presented by an affine map, and the row that
  this one merged into says what that leaves unmeasured), where the
  middle reads the whole rectangle's jet, so the centred form held the
  direct reading and could not narrow it.
  Instrumented over the topo and sweep fast sets, it ran 19 times in
  topo and 60 in sweep, and never narrowed it.
- `sign_on`'s `Zero::Corner` arm reads its numerator `n·Φ_xy`, and
  `curving` its `n·Φ_ww`, through `Presented::dotted`, in the carrier's
  frame on an analytic chart. On a spline chart both still read the
  world box dotted with `n`: no centred form of a second derivative
  is read without the third, which the spline jet does not give.
  `cornered`'s mixed coefficient on a spline chart is now `n·Φ_xy`
  read directly, where it was read by polarization.

What remains is that spline residue, and the measurement this row asked
for on the apex census, which was not taken.

## Closed (2026-12-24, tracker clean-up): merged into `a-presentations-rate-along-a-cell-reads-the-charts-partials-in-world-coordinates-before-the-separators-gradient`

`a-presentations-rate-along-a-cell-reads-the-charts-partials-in-world-coordinates-before-the-separators-gradient` now carries this finding, its evidence and what its fix needs.
