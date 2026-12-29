---
id: a-stored-edges-reach-reads-the-vertices-of-a-loop-held-open
kind: issue
title: A stored edge's reach reads the vertices of a loop that a null edge holds open, which a site mint's leaves out
status: open
opened: 2026-12-26
priority: P3
cost: E
---



## What

A turn at a chart's singular point is levered at how far the face reaches from
the edge, bounded from below by the face's vertices. While a section is still
open on the face, a null edge holds its loop, and the chord that closes it may
part that loop's vertices from the edge. So a site mint leaves them out (PR 11365,
`site_rows` in `crates/topo/src/pcurves/site.rs`).

The other readers take the edge as the body holds it (`stored_reach`,
`crates/topo/src/pcurves/decision.rs`, through `WedgeReach`), and read every loop's
vertices, an open one's too. A split run in the middle of a join does so. Found by
reading, in the review of PR 11365; no scene is known where it matters. The worst
it can do is decide a turn that tier 3 then refuses on the finished body, since
tier 3 reads each again.

## Why not with the fix

`WedgeReach` reads a face's vertices once and keeps them, for readers of finished
bodies as well, the wedge and copy doors among them. Leaving out an open loop
there changes what every one of them reads, or wants a second way to build it.

## Done when

One rule says which vertices bound a reach from below, and both readers use it.
