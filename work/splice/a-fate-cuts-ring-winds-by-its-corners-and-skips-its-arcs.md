---
id: a-fate-cuts-ring-winds-by-its-corners-and-skips-its-arcs
kind: issue
title: A fate cut reads a planar ring's winding from its corners, whatever arcs join them
status: open
opened: 2026-12-23
priority: P1
cost: M
---


Found while answering, for PR 10039, which other readers take a loop's way
round from a chord polygon
(`sectarms/a-faces-area-sign-is-read-off-its-chord-polygon`).

`crates/topo/src/boolean/fate.rs:1476` closes a ring with a kept edge and
asks which of the two loops winds counterclockwise, to choose the new
face's outer loop. The ring's side of the polygon is its vertices alone.
The kept edge's side has seven points along the curve.

**By reading, not run.** Say the ring's one edge between the cut's ends is
an arc that dips below its chord, and the kept edge dips less. The loop is
the lens between the two. The polygon is the region between the chord and
the kept edge, which lies on the other side, so its sign is the opposite
one and the outer loop and the ring change places. A gate after the cut may
refuse that; which one was not checked.

**What is owed:** a body that reaches it, or the reason none can. Then the
ring's own edges in the sum, with what sampling leaves out paid for: the
kept edge's seven points do not bound its area either.
