---
id: an-edge-a-blend-tool-lets-go-of-stays-lit-as-the-selection
kind: issue
title: an edge or a face a second click lets go of stays lit, as the selection, so it looks held still
status: closed
opened: 2026-12-23
priority: P3
cost: E
branch: ux/easy-picks
closed: 2026-12-24
pr: 10254
---


## Finding

Found by `ux/small-ends`, driving the blend tool (1280×800, main at
`896619002`). Two upright edges of a box are picked and the first is
clicked again. The tool's line goes from `2 edges` to `1`, but the edge let
go of is still lit from end to end: the click that let it go also selected
it (`Tools::feed_drawn` in `crates/viewer/src/app.rs` copies a pick that the
session then performs as a selection). The selection's line is solid and a
held edge's is two rails, both in one colour, so at a glance both edges are
held. The next pick puts it out.

The re-pick tool at a blend's edges, and both tools that hold a shell's
faces, do the same.

**Done when** what a second click lets go of is no longer lit once the
pointer leaves it.

## Closed (2026-12-24)

PR 10254. What is let go of leaves the one body it was on selected.
