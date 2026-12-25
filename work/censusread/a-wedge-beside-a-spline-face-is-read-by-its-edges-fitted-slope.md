---
id: a-wedge-beside-a-spline-face-is-read-by-its-edges-fitted-slope
kind: issue
title: The wedge of material at a spline edge beside a spline face is read by the edge's fitted slope
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Found by reading, 2026-12-25 (CENSUSREAD, `edge-direction-error`), while
merging the two-faces direction with main's sheet proof. **No body shows it
yet.**

## The reading

Two edges that run together have their material read by the wedge at each
(`curved_edge_at` in `crates/topo/src/census.rs`). A spline edge's direction
there is its two faces', with an error (`census::ground`), except where one of
the two is a spline face: `ground` needs a bound on how fast a face's normal
turns, and a spline face has none there. So beside one the wedge takes the
spline edge's own tangent, and charges it no error. Tier 3 certifies where a
spline lies and says nothing of its slope
(`crates/topo/src/link/README.md`, "A spline edge's direction").

## What it can get wrong

A sheet is `n × t`, so a slope off by `δ` turns the sheet along the edge, to
first order, and changes the angle between two sheets by the order of `δ²`.
A slope some tens of degrees off can read two wedges that rest as overlapping,
or the other way. `census::run_sheets`, which proves the sheets apart along the
run, encloses the same tangent.

## Done when

- First, a body: two solids that meet along a spline edge of a spline face, its
  slope off by a radian over a few ε at the point that is read.
- The direction is `n₁ × n₂`, the spline face's normal read at the edge's image,
  with a bound on the error from that face's certified net, or the wedge is
  undecided.
