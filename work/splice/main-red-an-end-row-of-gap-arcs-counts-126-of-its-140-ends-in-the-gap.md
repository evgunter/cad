---
id: main-red-an-end-row-of-gap-arcs-counts-126-of-its-140-ends-in-the-gap
kind: issue
title: Main red (slow set): a row of ends at the gap's edge finds 126 of its 140 arcs' ends in the gap at f64
status: open
opened: 2026-12-27
priority: P2
cost: E
---


## The finding

`curve_face::end_gap_edge_rows::an_end_at_the_gaps_edge_inside_the_zero_keeps_its_meeting`
(`crates/geom-brep/src/curve_face/end_gap_edge_rows.rs:439`), a row of the
slow set, asserts that all 140 of its stored arcs' ends still read in the gap
at `f64`, and finds 126. Run alone on `origin/main` at `4efad8e795e`
(2026-12-27, default ε) it fails so. Every arc still keeps its end's meeting:
the count alone is red, so 14 arcs no longer pose what the row is there to
ask.

## Not known

Which change moved the 14 distances. The row reads
`carrier_distance::distance` at an end, so a change to a torus's or a wall's
distance, or to the point it is read of, would do it.

## What would close it

Find the change, and take 14 arcs again that read in the gap (`ARCS`), or pin
the count that is true with why.
