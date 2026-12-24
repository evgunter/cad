---
id: a-toruss-shared-wall-image-running-on-into-an-unshared-curve-that-is-no-wall-image-is-read-by-no-run
kind: issue
title: A torus's shared wall image running on at a straight angle into an unshared curve that is no wall image is read by no run: reading_in's wall arm answers before the straight-angle reading is asked
status: open
opened: 2026-12-23
priority: P3
cost: M
---


## Finding

From PR 9967's review (2026-12-23), by reading the code. `reading_in`'s
one-shared arm (`crates/topo/src/injective.rs`) takes a torus's shared wall
image first (`wall_image`), and answers `Walls`, `Wedge`, `Wall` or nothing
there. An unshared next edge that is curved and no wall image, a section
spline say, gets nothing, so the corner is never asked `run_at`, which reads
the same corner on every other chart, and on the torus where both edges are
shared.

It refuses a valid body and certifies nothing wrongly. No body is known to
reach it.

## What a fix needs

Ask `run_at` where the wall arm has no reading. `past_read`'s argument reads
no kind of edge. What stays open is whether a separator then parts the pair:
a wall image is read against a plane's carrier alone (`first_order`'s
`walled` gate).
