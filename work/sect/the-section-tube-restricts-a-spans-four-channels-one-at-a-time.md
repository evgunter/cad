---
id: the-section-tube-restricts-a-spans-four-channels-one-at-a-time
kind: issue
title: The section tube's cover and five other readers restrict a span's channels one at a time, forming the same ratios for each
status: open
opened: 2026-12-23
priority: P3
cost: C
---


Found by SECT's `sect/projected-certificate-cost` lane (2026-12-23), as
the sweep for the shape it fixed in the projected certificate.

`Span::bernstein_rows` (`crates/geom-core/src/spline/blossom.rs`) cuts
several channels of one span at one pair of ends, forming each level's
ratio once for all of them, bit for bit what each gives alone.
`Span::with_channels` does the same for a caller outside the crate, refuses as
`SpanRow` does, and cuts the channels' derivative on the same ratios
(`SpanChannels::restrict_with_derivative`). A curve's own box and derivative
over a range (`NurbsCurve3::span_enclosure`, `span_deriv`) go through it since
PR 12112. These still cut one channel, or one line, at a time:

- the span cover's Bézier rows (`rows` in
  `crates/geom-brep/src/ssi/certify.rs`, four channels a span): 39 760
  restrictions in unit ball ∪ rod, 1 187 M instructions of the main
  thread's 74 156 M (1.6 %, opt-level 3, default ε). 29 % of a lone
  channel's restriction is its ratios, so sharing them among four is
  worth about a fifth of that.
- `ChartRows::part` (the same file): three rows of a pcurve's span, at one pair
  of ends;
- `SpanNets::of` (`crates/geom/src/curves/nurbs.rs`): four channels, each
  restricted and then restricted again for its derivative, once a span for
  `SpanDers`. Its ends are the span's held knots, which may be wider than
  points;
- `read_net` (`crates/geom/src/surfaces/nurbs.rs`): four channels of each line
  of a cell's net, along `u` and then along `v`;
- the quadrature's cells over an elliptic wall
  (`crates/geom-brep/src/props/quad/ellipse.rs`): the same, four channels, each
  line of the net;
- a wall's Bézier net (`crates/geom-brep/src/wall_touch.rs`, `bezier`): each
  line of a height's and of a weight's net, all lines of one axis at one pair
  of ends.

None but the first is timed.

What closing it takes: each through `Span::with_channels`, with a row that the
enclosures are the same bits. For the last three the lines at one pair of ends
number `p + 1` as well as four, and `with_channels` takes a number of rows
fixed at compile time.
