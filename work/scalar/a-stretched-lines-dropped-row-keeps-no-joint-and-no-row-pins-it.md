---
id: a-stretched-lines-dropped-row-keeps-no-joint-and-no-row-pins-it
kind: issue
title: A stretched line's dropped net row takes its joint elements with it, and no row pins that
status: closed
closed: 2026-12-26
opened: 2026-12-14
priority: P3
---


**What is unpinned.** When `topo::transform` `map_isometry` drops a net
row on a half-edge whose line it stretched (`geom_brep::RowStretch::NotCarried`),
it also removes the joint element into that half-edge and the one into
its successor, as `Body::joints`' contract asks of a door that leaves a
half rowless (`mirror::mirror_body` clears every joint the same way).
Keeping both, or only the outgoing one, reds no row in the tree
(review of PR 9225: green on its rows and on topo's and sweep's fast
sets).

**Why no fixture reds it today.** A joint element is an integer deck
element between two images' ends (`crate::joint`). The stretch moves
neither end by more than rounding, and the general lane derives the
dropped image again as the same chart curve, so completion would read a
kept element as the element it stores. A difference needs a
re-derivation that lands on another branch of a closed chart: an
off-iso straight edge on a spline wall closed in `u`, crossing its seam
at a vertex beside the dropped half-edge, whose derived image starts a
period away from the dropped one.

**The pin.** Build that fixture (a closed spline wall with a flat panel
and a diagonal edge across the seam vertex, through STEP import or the
construction doors) and show a kept element red at tier 3 after a
squaring move. If no derivation can change branch, say so here and
close this row.

## Closed (2026-12-26)

No row is dropped by a move any more. A stored direction holds its
vector as made and is read as the unit vector along it, so a motion
changes no line's parameter and every row on it is carried
(`work/oneround/a-directions-image-is-kept-squared-or-refuted-on-a-rounding-charge.md`).
`RowStretch` and the drop went with the factor.
