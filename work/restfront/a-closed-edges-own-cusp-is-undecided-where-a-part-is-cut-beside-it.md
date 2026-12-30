---
id: a-closed-edges-own-cusp-is-undecided-where-a-part-is-cut-beside-it
kind: issue
title: a closed spline edge that leaves its one vertex along the ray it comes back on is undecided where one of its parts is cut in the band of the cusp
status: open
opened: 2026-12-29
priority: P3
---


## Finding

By inspection. No body that does it is on record.

Check 9's loop arm reads an edge against itself as parts that run on
(`crates/topo/src/loop_crossing.rs`, `edge_meets_itself`). A closed edge's
first and last part share its one vertex. Where the edge leaves the vertex
along the ray it comes back on, a cusp, the two parts stay in each other's
band for a while. A cut that falls there leaves a second part that starts
inside the last part's band and shares no end with it, so it is not shown
apart, and the loop is refused `LoopSelfMeetingUndecided`.

Two different edges had the same trap, and there the whole edges are asked
with the end they share (`Arm::wholes_apart`). One edge has no such question:
read whole against itself it is never apart.

It refuses, and never passes.

## What a fix needs

A cut that is placed clear of the vertex's band, or a reading that takes the
first two parts of the edge as one against the last.
