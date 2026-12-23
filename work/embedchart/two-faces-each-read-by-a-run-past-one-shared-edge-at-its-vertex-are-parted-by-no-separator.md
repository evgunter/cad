---
id: two-faces-each-read-by-a-run-past-one-shared-edge-at-its-vertex-are-parted-by-no-separator
kind: issue
title: Two faces each read by a run on past one shared edge at its vertex are parted by no separator: past_read wants a partner whose zero is on the shared cell, so the pair splits to the depth floor
status: open
opened: 2026-12-22
refs: [two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens]
---

## Finding

From `embed/stuck-junction-trace` (2026-12-22, main `cf43dad81f`, f64,
ε 1e-9, depth 40, 65,536 pairs). **Seen only in a scratch build** that
lets a sphere and a torus read a run through a straight angle
(`STUCKJ_RUN` and `STUCKJ_RUNREAD` of `probes/stuck-junction/` at
`cd9e99a931`). No body is known to reach it on main, where such a sphere
corner is unread and `Structural`.

The sphere `5v7` and the torus face `10v1` of the spline-edge union
(donut ∪ moved ball, `germ_sphere_torus_placements`), asked alone, refuse
`Uncertified { Edge 28v1, Departure }` at the depth floor after 1,293
splits in 330 s. The last cells close on 13v1 and 14v1, the ends of the
shared section edge `28v1`. There both faces are presented, each by a run
on past the vertex along an edge the other does not share:

- the sphere from `28v1` on along `12v3`, a straight angle of the section;
- the torus from `28v1` on along its own seam line, `5v3` or `7v5`.

`past_read` (`crates/topo/src/injective.rs:20966`) reads a side that runs
past the shared cell only against a partner whose zero is on the shared
cell. Here neither is, and every cell holding the vertex reads both faces
so.

## What a fix needs

A separator for two runs that share one arc and part at its end, or a
presentation of one of the two that stops at the vertex. It is needed
only once a sphere reads the one-shared straight angle (the row in
`refs`, choice A's second half).
