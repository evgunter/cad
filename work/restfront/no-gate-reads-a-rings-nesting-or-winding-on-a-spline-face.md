---
id: no-gate-reads-a-rings-nesting-or-winding-on-a-spline-face
kind: issue
title: No gate reads a ring's nesting or winding on a spline face, where the analytic arms refuse RingWoundWithFace
status: closed
opened: 2026-12-20
priority: P1
cost: M
closed: 2026-12-24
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

## Closed: tier 3 asks the volume's proof

`one_region::region_errors` asks a spline face with a ring for
`spline_trim::loops::loops_bound_a_region`, the proof that the face's volume rests
on: a ring wound as its outer loop is refused `RingWoundWithFace`, one
outside it `RingOutsideOuter`, one inside another `RingInsideRing`, and two
loops not shown apart `LoopsNotShownApart`. Built bodies hold each
(`crates/sweep/tests/one_region_on_a_spline_sheet.rs`). A face one of whose
loops winds the chart is still not read:
`the-region-arm-is-silent-on-spline-faces-and-off-admits-edges`.

**No public verb was found to make such a body**, so it was no P0. Cuts of
a lofted wall by bricks, at 1e-9 and 1e-6, placed each ring rightly or
refused: a brick 0.1 m down to -1e-6 m from the wall's rim, a second one as
near an earlier window, one round it and one inside it. `shell` refuses two
windows whose walls would meet (`WallClearance`), and STEP import refuses a
ring on a curved patch. The construction tier makes them.
