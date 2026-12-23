---
id: meeting-stations-reads-a-shared-vertex-from-the-first-edge-and-first-use-that-has-it
kind: issue
title: meeting_stations takes a shared vertex's chart point from the first edge and first use that has it, so at a seam or a vertex a loop passes twice the sheet it reads depends on edge order
status: open
opened: 2026-12-01
priority: P3
cost: M
---


## Finding

Read, not measured: from a designer weighing EMBED's row
`a-vertexs-reading-on-an-edge-is-spelled-privately-by-each-reader-that-joins-at-it`
(2026-12-01, `[ev]` PR 7991). Filed by the EMBED orchestrator.

`meeting_stations` (`crates/topo/src/clearance.rs`) needs the chart
point of a vertex two faces share. It takes it from the first edge,
and the first use of that edge, that has the vertex. A vertex has no
one chart point on a face: on a seam it has two (one on each sheet),
and a loop that passes a vertex twice has one per pass. So which point
this reads there depends on the order the edges are stored in.

No body was built that reads the wrong sheet; whether one exists is
the first thing to find out (a seam vertex shared with a second face; a
pinch).

## What a fix needs

The chart point of a shared vertex is a joint's, not a vertex's. If Ev
ratifies PR 7991, the door reads each joint once and names it per edge
use; this reader then takes the joint of the use it is asking about.
Until then, a row that pins what it reads at a seam vertex.

## Beside it

`clearance::Side` takes any body, and the module's docs say the bound
at a joint "is the body's, not this module's": nothing in the signature
says the body's rows were read by tier 3. `docs/DESIGN.md`
`[unrepresentable]` calls a signature a claim. The designer did not
weigh it; it is a question for whoever lands the at-rest gate
(`work/embedgate/the-at-rest-gate-certifies-embedding.md`), where a
finished body is the only caller.
