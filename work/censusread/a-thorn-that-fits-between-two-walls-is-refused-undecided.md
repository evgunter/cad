---
id: a-thorn-that-fits-between-two-walls-is-refused-undecided
kind: issue
title: A valid solid whose thorn stands clear between two tangent walls is refused undecided
status: open
opened: 2026-12-28
priority: P2
cost: H
---

Left by `a-thorn-inside-a-voids-gap-is-called-a-crossing` (closed). Priority
P2: a valid body refused. The known ones are put together by hand, and no
boolean tried makes one.

## What

Where two walls of a solid are tangent at a point and part there, a thorn of
the solid's own material can stand in the gap with its tip at the point,
touching neither wall. The solid is valid. Tier 3′ refuses it: the reading is
`TouchVerdict::Unread(InBand)` and the census reports
`BoundaryCrossesItselfUndecided`. `rest::lensed` (`crates/topo/src/link.rs`)
refuses every ring of horns whose ray lies on the pair's wedge `W`, whether it
fits or pokes through a wall, because nothing tells the two apart
(`crates/topo/src/link/README.md`, "A ring of horns on `W`").

The bodies are in `census/self_touch_curved.rs`:
`a_thorn_between_two_posts_is_no_crossing` and
`a_thorn_standing_in_a_cavitys_gap_is_no_crossing`, which pin the refusal.

## What would read it

One order down at the ring's ray, in the cut square to it: each wall is a
line there, at its bend along the ray, and the ring is a polygon at its edges'
bends. Every vertex decidedly between the two lines, the ring stands in the
gap; one decidedly past a line, it is a crossing, as it was called before.
A needle of void in a sliver is the same with material and space exchanged.

A ray on the bound of `W` is not covered by that: at a pinch the walls meet,
and at a mouth one of them ends.

## Done when

The bodies above rest, the same thorn through either wall is a crossing, and
one with an edge in band of a wall is refused.
