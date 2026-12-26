---
id: a-seam-no-sheet-reaches-can-leave-a-touch-unread-at-1e-6
kind: issue
title: At a band of 1e-6 a self-touch may read with a seam and not without it, or without it and not with it, where a tangent corner turns nearly half a turn
status: open
opened: 2026-12-24
priority: P3
cost: E
---

## Finding

A seam that no other sheet reaches is not joined
(`crates/topo/src/link/second_order.rs`, `joined`), so the faces on its two
sides are read as two corners. Where a corner, of the faces as cut or of the
whole sheet, turns nearly half a turn, the link can refuse at ε 1e-6,
`InBand` or `Curved(Unreadable)`, and rest when it is cut otherwise.

Met by `link::lens_rows::random_seams_never_change_an_answer` at high effort:
17 of about 29,600 decided links at 1e-6, and none of as many at 1e-9 and at
1e-12. Of the 17, 15 had a corner within 0.4 degrees of half a turn. The other
two, 1.05 and 3.07 degrees off, had a slot that opens within 0.4 degrees of
where the two walls cross again. The review of PR 10384 met losses at 1.0 and 1.2 degrees off. The
row counts them, and asks that they be few at 1e-6 and none below.

Nearer still (0.05 degrees), `FaceSector::tangent_on` refuses to build the
corner, `InBand`: its own turn does not read. Whether that is also the reading
behind the others is not traced. Each refuses, and none answers wrongly. A
seam at a half turn exactly, as an extruded wall's are, reads.

## Direction

Find the reading first. If it is the corner's own turn, joining every seam of
one carrier, which `joined` argues is sound up to a whole turn, would leave no
such corner where the whole sheet has none.
