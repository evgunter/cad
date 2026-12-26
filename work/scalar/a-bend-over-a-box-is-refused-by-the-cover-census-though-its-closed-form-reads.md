---
id: a-bend-over-a-box-is-refused-by-the-cover-census-though-its-closed-form-reads
kind: issue
title: A bend over a box is refused because the cover census cannot enter its faces, though the closed form measures them
status: closed
opened: 2026-12-26
closed: 2026-12-26
pr: 11343
priority: P1
cost: E
---

## Finding

`sweep::all a_tube_over_a_box_leaves_no_reading_undecided::a_bend_decides_at_sym_at_a_micron`
(slow set) is red on main since PR 11092 (bisected: it passes at `cdb2ead31d8`
and fails at `bf58c776d29`, that merge). A solid bend at `Sym<Interval>`, its
major radius `2 ± 1e-6`, is refused `VolumeUncomputable`, by
`ChartLoopRead::JunctionClosed` over `[0, 1.13e-6]`. Nothing wrong is built: a
sound body is refused.

The reading is not the volume's. The bend's torus faces are bounded by arcs, so
the closed form measures them, and its symbols close their loops exactly. The
cover census (`torus_region_cover`, `crates/topo/src/props/quad_lane.rs`) entered them in the
quadrature lane all the same, which has their chart images as intervals: there a
junction that is closed reads as a gap as wide as the box makes it. A census that
refuses is reported by check 7, so the body was refused for a second reader that
could not enter it.

## Mend

The census takes a face's area from the reader that measures the face: its closed
form where that reads, enclosed as the volume's sign reads it, and the lane's
entry for the rest (`torus_claim`). A census that refuses still refuses its
region.

Counted over `sweep`'s fast set and 588 rows of its slow set (names of tori,
tubes, rings, pins, boxes and the box scalars), at 1e-9: this bend's is the only
body *there* whose closed form reads a face that the lane's census refuses. The
defect is wider. At `Sym<Interval>` the review found every bend that it generated
and that built refused by the old reading, solid or hollow: `± 1e-6` on the major
radius, on the tube's or on the end angle, and `± 1e-5` on the major. Beside it
in the count stands one at
`f64` whose row stores a chart row on the wrong half-edge on purpose
(`completion_keeps_what_a_face_stores`), and which is refused all the same.
