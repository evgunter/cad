---
id: a-linear-separators-rate-or-sine-is-still-read-over-the-box-at-four-sites
kind: issue
title: Four sites in topo::injective read a linear separator's rate or sine over the interval box where rates_on's centred form would be tighter
status: open
opened: 2026-12-09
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
