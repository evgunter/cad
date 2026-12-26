---
id: a-boundary-chord-of-undecided-length-stays-on-the-record-where-it-cuts-nothing
kind: issue
title: A boundary chord of undecided length stays on the record where the census finds that it cuts nothing
status: open
opened: 2026-12-24
priority: P3
cost: C
---

Found building
`the-census-leaves-an-undecided-height-on-the-record-of-a-pair-that-holds-nothing`,
by reading. `edge_crossings` (`crates/topo/src/census.rs`) asks whether a
face's boundary edge has a length (`CensusRead::CrossChord`). Where that is
undecided and the edge, read as a chord, does not cross, the answer is "no
cut" and the length's escalation stays on the node. The drive takes it for
the reason the leaf is open, and for a sliver where the length is in the gap
at every member.

It costs a leaf only where a body at rest holds an edge whose length is in
the band's gap, which no pose here has shown. It is left because its cure is
not the pair's. A pair that is clear leaves nothing at all, and a chord of
decided length leaves its own verdict, so the box's record would part from
its members' if the escalation were dropped alone. The question to ask through the reader
door is the whole one, where this edge cuts, at every scalar, and that moves
the `f64` record of every edge that lies in a face.

**What would raise it from P3:** a pose that reaches it, which is a body that
the kernel builds and keeps with an edge between eps and `K` eps long, or a
box over which one shrinks into that range.
