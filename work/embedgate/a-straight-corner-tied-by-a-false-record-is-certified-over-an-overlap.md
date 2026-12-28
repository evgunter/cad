---
id: a-straight-corner-tied-by-a-false-record-is-certified-over-an-overlap
kind: issue
title: Two plane faces that share both edges of a straight corner are parted by the plane through its line, wherever a false record's edges lie
status: open
opened: 2026-12-28
priority: P3
cost: C
---

## Finding

Two faces in one plane meet along both edges of a corner that is straight. The
plane through the corner's line parts them (`injective::planes_through`), and
each face's side counts as lying on the line by the shared edge's name,
wherever its own edge is. So where a record names two edges as one that are
not, the pair is certified over an overlap of any depth.

`injective::near_one_edge` holds a tied edge's ends to one point for
`parted_edge_by_edge` alone (PR 10663). The older separators ask no such thing.

**Measured** by a review's drawing of PR 10663's corners (60,000 at exactly 180°,
the shared edges tied by a record, ε = 1e-9), with the PR's reading switched
off: overlaps up to 9.8e4 ε are certified (the largest offset drawn was 1e5 ε). With the reading on it certifies none
over 0.99 ε, and the others are as before. With the edges' pins drawn too, out of
the plane, a few such pairs turn up at other angles (90°, 184°, 214°).

## Who reaches it

Only a false record, as far as is known. The gate reads the records' sides
first (`census::self_ties`), and refuses such a body before the question is
asked. The turns row of `filled_corner_rows` leaves 180° out for this reason.

## Next

Ask `near_one_edge` of the tied edges `planes_through` lists, and see which valid
bodies it costs at three ε. If the check is wanted only as a second guard behind
the census, close this row with that said.
