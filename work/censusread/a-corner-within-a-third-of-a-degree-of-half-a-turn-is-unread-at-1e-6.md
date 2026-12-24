---
id: a-corner-within-a-third-of-a-degree-of-half-a-turn-is-unread-at-1e-6
kind: issue
title: At a band of 1e-6 a tangent corner within a third of a degree of half a turn makes the link unread
status: open
opened: 2026-12-24
priority: P3
cost: E
---

## Finding

A seam that no other sheet reaches is not joined
(`crates/topo/src/link/second_order.rs`, `joined`), so the faces on its two
sides are read as two corners. Where one of them turns nearly half a turn,
the link refuses at ε 1e-6, `InBand` or `Curved(Unreadable)`, though the same
link without the seam rests.

`link::lens_rows::random_seams_never_change_an_answer`, 60,000 random links
at each ε: 4 such links met at 1e-6 before the run stopped at the fourth,
at 19,583. Their corners are 0.05, 0.10, 0.25 and 0.27 degrees off half a
turn. None at 1e-9 or at 1e-12. The row now draws no corner within a degree.

Not traced to the reading that is in band. It refuses and never answers
wrongly. A seam at a half turn exactly, as an extruded wall's are, reads.

## Direction

Find the reading first. If it is the corner's own turn, joining every seam
of one carrier, which `joined` argues is sound, would leave no such corner
where the whole sheet has none.
