---
id: a-span-read-against-a-far-conic-reads-its-points-with-no-door
kind: issue
title: The point-against-span readers read a far conic with no rounding-reach door, so one curve_face pass refuses its edge members and answers its vertex members
status: open
opened: 2026-12-13
priority: P2
---


Filed by `conic/far-touch` (PR 9160), at the review's request.

## Finding

`curve_pair::read_within_rounding_reach` (`crates/geom-brep/src/curve_pair.rs`) now refuses typed (`Unsettled::KernelLimit`) a pair of spans whose farther lever passes the band's rounding reach. It is called by `curve_pair::meet` and `pose::pose`.

The point-against-span readers have no such door: `Span::contact`, `Span::place` and `Span::read` (`crates/geom-brep/src/curve_pair/span.rs`). They read a point against a far conic's span the same way the walk did before the door: on points evaluated about the conic's stored point, uncharged.

Their callers:
- topo's census (`census.rs`, `census/curved.rs`);
- `boolean/slit.rs`;
- `region.rs`;
- `splitting/containment.rs`;
- `curve_face::pass` (`crates/geom-brep/src/curve_face.rs`, its `vertex` closure on `span.contact`).

So within one `curve_face::pass` over a far conic's span:
- its edge members go through `meet` and refuse at the kernel's limit;
- its vertex members go through `Span::contact` and answer.

The pass therefore mixes refused and answered readings of the same span at the same band.

## Settles when

A point read against a span past the band's rounding reach refuses with the same typed ending, through the one predicate the pair door reads (the span's lever against `Band::rounding_reach`). Or a stated argument shows that a point-against-span reading cannot be decided wrongly there, and a row pins a vertex member and an edge member of one far `curve_face::pass` reading consistently.
