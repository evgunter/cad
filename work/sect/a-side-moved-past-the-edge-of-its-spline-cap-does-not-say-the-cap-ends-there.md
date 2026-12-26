---
id: a-side-moved-past-the-edge-of-its-spline-cap-does-not-say-the-cap-ends-there
kind: issue
title: topo: a side moved past the edge of its spline cap refuses without saying that the cap ends there
status: open
opened: 2026-12-26
priority: P3
cost: S
---

Take a box whose top wears a spline chart that ends at the box's own sides,
hold the cap and move a side outward. The moved plane meets the chart nowhere,
because the chart ends where the side stood. The refusal is
`ReplaceFaceError::EdgeSection` with `SectionVerdict::NoBranch`
(`crates/topo/src/offset_derive.rs:122`), "the moved surface no longer meets
the neighbour there". It is right, and does not say that the neighbour's chart
ends there, nor by how much the move passes it.

`ReplaceFaceError::ReanchorPastCarrierEnd` (`crates/topo/src/replace_face.rs:709`)
does say it, with the gap, where a corner lands past the end of a held curve.
With one side moved out and the next one in, main before PR 11177 refused at
that corner and named the gap. On PR 11177 the edge of the outward side refuses
first, as `EdgeSection`: 180 of 600 random poses with a side moved outward. In
the other 420 both say `EdgeSection`.

What would close it: where a section with a bounded chart has no branch, read
whether the moved plane stands off the whole chart, and by how much, and say so
in the refusal.
