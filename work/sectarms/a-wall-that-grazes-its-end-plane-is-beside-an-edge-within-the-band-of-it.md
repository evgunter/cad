---
id: a-wall-that-grazes-its-end-plane-is-beside-an-edge-within-the-band-of-it
kind: issue
title: A wall that leaves its end's plane at a grazing angle is read as beside an edge that stays within the band of it past the end
status: open
opened: 2026-12-26
priority: P3
cost: M
---

`chart_beside` (`crates/topo/src/boolean/slit.rs`) answers that an edge lies
inside no face on a spline chart where a plane parts the two. It reads the
control points off the end to the band's upper end (10 ε) and the end itself to
its zero (ε). A chart that leaves the plane at a grazing angle therefore stays
within ε of it for a stretch past its end, and an edge there is within ε of the
wall while the answer is that it is not in the face.

Measured on the function alone by the review of PR 11583: row heights
(0, 11ε, 1 m), a metre apart along the plane, stay within ε of a circle's plane
for 6.2e-5 m at ε 1e-9 and 2.0e-3 m at 1e-6; (−ε, 11ε, 11ε) for 0.17 m.

The same holds for a line within ε of the wall, past the end. At ε 1e-9, rows a
metre apart at (0, 11ε, 1 m) keep within ε for 0.06 mm, and at
(0, 11ε, 11ε, 11ε, 1 m) for 21 mm; the answer was yes for a line about 1 cm in.

No body is known to reach it: the review drove 162 operations on lofts with flat
feet, and at 1e-9 all refused, by one reader or another, with the rule or
without it. A loft that leaves its foot so flatly, with a cylinder or a block set
in the foot's plane, refuses `SplineCrossingUnsettled`
before the parting is asked: `Floor` at eps 1e-7 and 1e-9, `Spent` (the
`span_chart_boxes` cap) at 1e-6, 1e-11 and 1.37e-12. The row
`a_loft_that_leaves_its_foot_flat_refuses_before_the_parting`
(`crates/sweep/tests/a_block_whose_side_holds_part_of_a_lofts_rim.rs`) pins that
refusal, so whoever cures it meets this.
