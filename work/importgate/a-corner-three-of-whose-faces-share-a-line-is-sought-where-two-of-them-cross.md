---
id: a-corner-three-of-whose-faces-share-a-line-is-sought-where-two-of-them-cross
kind: issue
title: step-import places a corner of four faces, three of which share a line, where two of those three happen to cross, metres away
status: closed
opened: 2027-01-02
priority: P1
cost: E
closed: 2027-01-02
pr: 12431
---


Found by PR 11562's review (`review/PR-11562/vertex-1.53m/` on
`importgate/review-two-bands`).

Two wedges of different angle stacked on one corner line, turned off the axes
and printed to 7 or 8 digits. Where they meet, a corner is on four planes, and
three of them share the corner line. At those digits the three no longer share
it exactly: one crosses the other two's line at a sine of about 1e-8, metres
from the corner. `rooted` (`crates/step-import/src/build.rs`) took the first
crossing that reads as one and did not ask the fourth plane, which crosses at
the corner. The file was then refused as one whose "statements miss each other
by 1.5 m", and up to 27 m.

No wrong body came of it: a crossing beyond the file's band always refuses.

## Closed

A crossing that the file's printed point disagrees with is passed over while
another may answer, and a plane that grazes the edge as read at the corner does
not place it. Held by
`a_corner_on_a_line_three_faces_share_reads_back` and
`build::tests::a_far_crossing_places_no_vertex_while_another_may`.

The files that refused for this still refuse, for what
[`a-corner-of-four-faces-printed-coarser-than-eps-has-no-point`](a-corner-of-four-faces-printed-coarser-than-eps-has-no-point.md)
says.
