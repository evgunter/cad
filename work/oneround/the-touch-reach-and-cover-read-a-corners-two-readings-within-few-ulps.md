---
id: the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps
kind: issue
title: The injective touch, reach, cover and periodic sheet overlap read two readings of one value within few_ulps, and two valid classes refuse without it
status: closed
opened: 2026-12-11
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
design: true
refs: [9030, 9588]
closed: 2026-12-27
pr: 9588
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

**What the slack stands between** (a reading of the code, not traced to
the cell; the same question as embedsmooth's
`work/embedsmooth/the-reach-reads-a-joints-enclosure-and-the-touch-its-held-value-so-ks-tie-is-open-again.md`,
which EMBEDSMOOTH holds): at a
corner the reach reads an edge's end as its joint's enclosure, the hull
of the meet and both images' own evaluated ends
(`clearance::image_ends`, `pcurves::Lift::joint_reading`), so the end
passes the other line by a rounding; the touch reads that line's held
value (`Iso::at`). These are two readings of one vertex.

## What is open

Which reading of a corner's end the reach, the cover and the touch
share. Any answer is measured on the four bodies above, at both
scalars, with these slacks deleted.

## The sheet's overlap on a periodic axis (a second class)

The measurements in this section and the one above were taken on an
experimental tree with the slacks deleted, not on the tree as merged.

U13 also had to keep `chart_slack` at `sheets`' overlap of a cell with a
copy of the face's extent on a periodic axis (the copies themselves are
now moved by enclosed turns, and the no-period overlap is exact). Read
exactly, four `f64` rows that base embeds refused on `Departure`: the
half cone cut through its axis, as built (`Uncertified { 1v1, 3v1,
Vertex(2v1) }`), the cone wedge past a half turn, the cylinder–cylinder
tee, and the cut rod with a right-angle stub
(`self_intersection_proves_injectivity`). The only decision that moved
on the two cones was this overlap, read as met 1,421 and 1,008 times.

A whole-turn window is sized a turn's enclosure wide
(`injective::turn_from`), a rounding past a turn so that every angle has
a value in it. A cell at its end therefore overlaps the next copy of the
extent by an ulp-wide sliver that is the window's own start again, and
read exactly the cell meets two copies, `Local` at every depth. The
slack stands between the window's sizing and the overlap read forward.

What is open: how the overlap reads a whole-turn window's overhang past
a turn. The walk's grid is cut on that window, so the answer binds it.
Any answer is measured on the four rows above with this slack deleted.


## The fork (2026-12-18)

Two designers weighed C1 and C2 under the design-fork protocol, over three rounds, and agreed. The outcome is `[ev]` PR 9588, which adds one "Float rounding" bullet: an enclosure of one value, met with an exact value, is read three ways, and "holding" is read as the same, conceding only the enclosure's own width.

- The unit `the-injective-chart-reads-an-enclosure-against-a-cells-side-three-ways` builds on that bullet. It merges only after Ev answers.
- Two follow-ups are filed as P3 rows: `a-value-moved-by-whole-turns-is-a-count-and-its-stored-value` and `is-one-value-per-line-at-rest-needed-by-any-reader`.

## Closed by PR 9588

The touch and the sheet's overlap read an enclosure as it is, and their allowances are gone. What the cover asks still allows a few roundings at each end, and has its own row: `work/embedchart/the-covers-want-is-taken-few-ulps-in-at-each-end.md`.
