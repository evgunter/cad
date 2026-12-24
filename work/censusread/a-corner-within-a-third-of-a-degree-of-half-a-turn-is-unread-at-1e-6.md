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

Met by `link::lens_rows::random_seams_never_change_an_answer` at high effort:
4 such links in 19,583 at 1e-6, their corners 0.05, 0.10, 0.25 and 0.27
degrees off half a turn. At 1e-9 one link in 60,000 is read one way only, and
at 1e-12 none. The row
counts them, with the links whose slot opens within a degree of where the two
walls cross, and asks that they be few.

Nearer still, `FaceSector::tangent` refuses to build the corner, `InBand`: its
own turn does not read. Whether that is also the reading behind the four is not
traced. It refuses and never answers
wrongly. A seam at a half turn exactly, as an extruded wall's are, reads.

## Direction

Find the reading first. If it is the corner's own turn, joining every seam
of one carrier, which `joined` argues is sound, would leave no such corner
where the whole sheet has none.
