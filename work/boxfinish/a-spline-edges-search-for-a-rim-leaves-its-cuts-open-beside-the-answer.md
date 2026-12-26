---
id: a-spline-edges-search-for-a-rim-leaves-its-cuts-open-beside-the-answer
kind: issue
title: A spline edge read against a junction's rim leaves its search's cuts open beside the answer
status: open
opened: 2026-12-25
priority: P2
cost: E
---

**Read** in the rows `a_spline_edge_leaves_a_rim_to_its_own_side`
(`crates/topo/src/boolean/sectors.rs`) and `a_spline_edge_is_read_off_the_rim` (`reduce.rs`):
the side and the feet are right, and the record holds undecided readings beside them. No
document was seen to meet it. The rods, balls and bells that are driven have no spline edge.

**Which.** An edge at a junction is read against the rim's circle by `tangent_line::span_on_locus`,
which is `geom_brep::curve_pair::meet`. For a spline that is the walk of two edges, piece against
piece (`crates/geom-brep/src/curve_pair/walk.rs`). A piece that is not shown clear is cut, and the
readings that did not show it (`surely` and `within`, through `k_stats::decide`: `PairWalkRead::Clear` 22,
`FootClear` 48 and `FootPiece` 24 in the first row) stay
undecided on the record. The answer rests on what the cut pieces read. A line or a circle against
the rim has a closed form and leaves none.

PR 10980 (`attempts/meet-records-its-answer`) makes `meet` record its answer and lists the places
where the walk cuts among what it passes over in silence. This row is that change seen from the
junction, and nothing is to be built for it here.

**Closes when** the two rows hold that nothing is left open.
