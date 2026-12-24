---
id: no-gate-reads-a-rings-nesting-or-winding-on-a-spline-face
kind: issue
title: No gate reads a ring's nesting or winding on a spline face, where the analytic arms refuse RingWoundWithFace
status: open
opened: 2026-12-20
priority: P3
cost: M
---


Filed by BOXFINISH's `boxfinish/spline-sense-gate` (PR 9650), from its
review.

## What

On an analytic curved face a ring is read against its face: wound with
the face rather than against it, it refuses `RingWoundWithFace`
(`validate.rs`, the region arm's readings), and its place in the outer
loop's region is read by the region arm (`one_region.rs`). On a spline
face neither is read:

- the region arm answers nothing for a spline chart
  (`work/restfront/the-region-arm-is-silent-on-spline-faces-and-off-admits-edges.md`);
- check 6's spline reading sums every loop's signed area together
  (`topo::spline_trim::chart_side`), so it reads the face's side, not
  each ring's winding. A ring wound with its face adds its area instead
  of taking it off, and the face's side still reads as the outer
  loop's wherever the outer loop's area is the larger.

So a spline face whose ring is wound the wrong way, or lies outside its
outer loop, passes tier 3. Not built: no such body was made here.

## What would close it

A per-ring reading on a spline chart: each ring's own signed chart area
against the outer loop's (the sign `chart_side` already computes per
chain), and its place through the spline trim's ring rule
(`spline_trim::Trim::ring_shift`).

## The volume lane reads it (SECTARMS, PR 10291, 2026-12-24)

A ringed spline face has a volume now, and the lane asks
`loops_bound_a_region` (`crates/topo/src/spline_trim/loops.rs`) first: each
ring in its place, wound against the outer loop, clear of every other loop
past the band and inside no other ring. So such a body no longer passes
tier 3: it refuses `VolumeUncomputable`, `RingWoundWithFace` for a ring
wound with its face. What is left of this row is the reading by the region
arm itself, which names the loops as a fault of the body and not as a
volume that could not be had.
