---
id: the-section-tube-restricts-a-spans-four-channels-one-at-a-time
kind: issue
title: The section tube's cover restricts a span's channels one at a time, forming the same ratios for each
status: open
opened: 2026-12-23
priority: P3
cost: C
---


Found by SECT's `sect/projected-certificate-cost` lane (2026-12-23), as
the sweep for the shape it fixed in the projected certificate.

`Span::bernstein_rows` (`crates/geom-core/src/spline/blossom.rs`) cuts
several channels of one span at one pair of ends, forming each level's
ratio once for all of them, bit for bit what each gives alone. One
reader still cuts channel by channel:

- the span cover's Bézier rows (`rows` in
  `crates/geom-brep/src/ssi/certify.rs`, four channels a span): 39 760
  restrictions in unit ball ∪ rod, 1 187 M instructions of the main
  thread's 74 156 M (1.6 %, opt-level 3, default ε). 29 % of a lone
  channel's restriction is its ratios, so sharing them among four is
  worth about a fifth of that.

A curve's own box and derivative over a range (`NurbsCurve3::span_enclosure`,
`span_deriv`) cut their four channels together since EMBEDGATE's
`embedgate/a-spans-cut-taken-once`, through `Span::with_channels`, whose door is
public and refuses as `SpanRow` does.

What closing it takes: the cover's rows through `Span::with_channels`, with a
row that the enclosures are the same bits.
