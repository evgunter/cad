---
id: a-fold-cut-where-a-third-edge-ends-passes-tier-3
kind: issue
title: Tier 3 passes a fold that is cut at a vertex where a third edge ends
status: open
opened: 2026-12-29
priority: P2
---


Tier 3 asks a vertex where the corner between two faces turns from convex to
concave whether the faces lie flat there, and refuses a fold and a pinch
(`turned_vertex_errors`, `crates/topo/src/validate.rs`). It asks only a vertex
that two edges share with nothing else. Where a third edge ends there too, a
fold that is cut at the vertex is passed over, and nothing says so.

**Who can meet it.** A body cut by hand, or read from a file, whose fold lies
where a face beside it is divided. The loft makes none: it reads each edge
before it cuts.

**What it would take.** With a third edge the two edges still border the same
two faces where that edge stands in neither of them: it divides what is on the
far side of the vertex. Each pair of edges at the vertex between the same two
faces is one corner, and is asked as it is now. What has to be shown first is
that both faces then keep one normal round the vertex, and which edges are the
two sides of one corner where a pair of faces meets there more than twice.

**Done when** a fold that is cut at a vertex of three edges is refused, and a
sound corner of three, a flat turn beside an edge among them, stands.
