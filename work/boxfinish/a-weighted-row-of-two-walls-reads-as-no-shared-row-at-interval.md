---
id: a-weighted-row-of-two-walls-reads-as-no-shared-row-at-interval
kind: issue
title: At Interval two walls on one row with a weight like 0.37 read as no shared row: the contact reader compares the products p·w, whose rounding has width
status: closed
opened: 2026-12-23
priority: P2
cost: E
refs: [10036]
closed: 2026-12-23
pr: 10036
branch: boxfinish/a-wall-is-compared-with-its-edge
---


Found by PR 10049's review, on main too.

**What.** `Posed::same_row` (`crates/geom-brep/src/contact.rs`) compares two walls' rows on `Posed::row`, the
homogeneous points `(w·P, w)`, value for value. At `Interval` a product such as `0.37·x` rounds outward, so it is wider
than a point, and `same_structure` never takes such a value for equal, itself included. The two walls then read as
sharing no row and `net_cover` answers `None`, where `f64` reads the row. At a unit weight the product is exact.

**Measured**, on random rows of two walls holding one net (`review_a_boxed_record_is_its_members`, branch
`review/knot-span-1`): no shared row at `Interval` in 1,934 of 1,934 weighted cases, and in none unweighted. With the
rows compared on the charts' own points and weights, all of them read. One record in 1,125 then differs from
its member's (both `Mixed`; the second piece a touch in the box and a crossing in the member), which is not looked into.

**What a boxed rational loft does because of it: nothing yet.** It refuses before the reader is asked. A loft with an
arc side refuses in its build at `Interval` and `Sym<Interval>`, at no width too, because the arc's weight
`cos(Δ/2)` is no single point (`inlane/an-enclosure-carrier-holds-point-weights-and-knots`). Measured on five arc lofts of
two and three sections. The gap opens once a boxed wall holds a weight that is a point and not 1, as a stated or imported
rational chart can, or once that row closes.

**Why P2.** No document reaches it (above). One that does is refused loudly: with no row read, check 4 carries a
crease by the walls' turn bound, or escalates (`wedge_chart_span`, `crates/geom-brep/src/edge_wedge.rs`; read, not run).
And PR 10036's rule closes it.

**What closes it.** PR 10036 (its unit `a-wall-is-compared-with-its-edge-and-never-with-the-other-walls-copy`) compares each wall with the edge and never with the other wall, so both comparisons of the
two nets go. Until then: compare the points and the weights, as `loft::one_row` does.

## Closed

By PR 10036: neither the contact reader nor the loft compares two walls' nets. `a_walls_copy_of_the_edge_is_not_the_other_walls` (`crates/geom-brep/src/contact.rs`) reads a weighted copy at `f64`, `Interval`, `Dual64` and `Sym<Interval>`.
