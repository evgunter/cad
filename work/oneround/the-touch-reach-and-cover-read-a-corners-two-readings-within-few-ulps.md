---
id: the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps
kind: issue
title: The injective touch, reach and cover read a corner's two readings within few_ulps, and a valid class refuses without it
status: open
opened: 2026-12-11
---


## Finding

From ONEROUND U13 (`oneround/chart-turns`), which deleted the injective
charts' ulp slack where a turn or an extent is read and had to keep it at
three readings: the touch (`few_ulps` in `crates/topo/src/injective.rs`
at `corner_cut`'s strictly inside, `line_on_side`, `vacuous`'s touch,
`present_chart_in`'s cell past a line, and the zero-width guard), the
cover and the reach (`inward`, read by `covered` and `meets`).

**With all of them exact, a class of valid bodies refused that base
embeds**: a reflex chart corner whose vertex lies on a walk cell's side
(`crates/sweep/tests/a_reflex_corner_on_a_cells_side.rs`, slow set).
At `f64`, as built: the bar on the donut's meridian plane, `T ∪ P`,
`Refused(Uncertified { 4v1, 10v1, Edge(17v1), Departure })`; the notched
half donut `T − P`, `Uncertified { 4v1, 7v5, Edge(18v1), Departure }`;
the vertex on the box face `T ∪ P`, `Uncertified { 5v3, 9v1, Edge(13v1),
Departure }`; the coaxial seam mirrored, `Uncertified { 4v3, 5v1,
Edge(14v1), Departure }`. All embedded on base (`0b4ea1f793`). The
mirrored notched half donut, which base refuses in six seconds, ran past
ten minutes.

**Bisected on the bar**: it holds only with both the reach and cover's
`inward` and the touch's cell-past-a-line slack restored; either alone
stays red. The decisions that moved on the bar: the reach read an edge
into a cell 182 times, the cover read a side uncovered 6 times, the
touch read a cell past a line as not outside it 835 times, and the
zero-width guard read a width 674 times.

**What the slack stands between**, as read, not traced to the cell: at a
corner the reach reads an edge's end as its joint's enclosure, the hull
of the meet and both images' own evaluated ends
(`clearance::image_ends`, `pcurves::Lift::joint_reading`), so the end
passes the other line by a rounding; the touch reads that line's held
value (`Iso::at`). These are two readings of one vertex, and the datum
that joins them is the meet, the other line's held value. A re-posing
that reads a corner's end as the meet alone is a change to what the
reach reads, which
`work/embedsmooth/the-reach-reads-a-joints-enclosure-and-the-touch-its-held-value-so-ks-tie-is-open-again.md`
weighs; it is not made here.

## What is needed

A design read of which reading of a corner's end the reach, the cover and
the touch share, then these three slacks deleted with it, measured on the
four bodies above at both scalars.
