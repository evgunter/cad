---
id: two-coincident-edges-read-a-wall-tilted-inside-its-own-lever-as-decided
kind: issue
title: Two coincident edges' wedges read a ruled wall tilted by less than its own lever allows as decided, though its arc comes back across the other sheet
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Split off `tier-3-prime-reads-two-coincident-pi-seams-on-a-material-crescent-ruling-as-disjoint`,
whose tangent case is built; found by HONEONE's
`honeone/arm-two-reads-the-wedges` (2026-12-22).

`census::line_wedges` levers each sheet at the edge's length (`wedge`,
`strictly_inside`). A cylinder wall that the edge is a ruling of, tilted
off another edge's sheet by `α` with `K·z/L < |α| ≤ z/ℓ` (`ℓ` the wall's
own lever, `min(clear, ρ)/2`), reads decided at first order, though its
arc is back across the other sheet within `2ρα` of the edge. PR 9625
measured that window for an edge in a face, and kept that case on the
chord reading. For two coincident edges pass 5 has no chord reading. The
second-order reading (`census::sheet_beside`) does not reach it either: it is
asked only where the first order reads one ray, at that same length.

Arm 2 keeps refusing a ruled line site between two solids for this
reason (`TouchSite::along_a_line`).
