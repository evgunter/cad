---
id: equal-wide-enclosures-are-read-as-one-value-by-six-readers
kind: issue
title: Two equal enclosures wider than a point are read as one value by six readers
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Found by the sweep PR 9980 makes of readers that take equal ends for one
number.

`SpanLocate::same_structure` states the rule: two enclosures with the
same ends are not proven to hold one real, so equal wide ones are never
read as one. These readers answer "the same" on equal ends that may be
wider than a point:

- `crates/sweep/src/blend/reach.rs` `same_frame`: a "yes" reads one
  band's bounds in the other band's meridian sheet. This is the one that
  could state a bound that does not hold.
- `crates/topo/src/spline_trim.rs` `close_gap`: a "yes" lays no segment
  between two ends of a chain.
- `crates/topo/src/props.rs` `vertex_rings`: a "yes" keeps one of two
  points of a polygon whose area and volume are then summed.
- `crates/topo/src/props/quad_lane.rs` `spiric_wall_edge` and
  `crates/geom-brep/src/props/quad/projected_edge.rs` `of_image`: a "yes"
  takes an image's radius for its chart's.
- `crates/geom-brep/src/extent.rs` `same_point`: a "yes" passes a check
  that two reaches were read at one point; the gap between their rays is
  carried either way.

At `Sym` the first three and the last also ask for the same computed
number, but two parameters over one bracket hold one enclosure, so the
question is open there and at `Interval` alike.

**Not established**: whether any document reaches one of these with two
different reals. Each caller expects a copied datum. At `Sym` the node
tells a copy from a coincidence
(`geom_core::bit_identity::eq_bits`); at `Interval` nothing does.
