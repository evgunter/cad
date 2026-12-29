---
id: a-union-of-two-differences-touches-along-a-fitted-edge-and-its-own-check-refuses-it
kind: issue
title: A union of two differences touches itself along a cut edge, and tier 3′ does not pass the body
status: open
opened: 2026-12-29
priority: P1
cost: H
refs: [a-finished-body-is-gated-at-tier-3-alone-so-a-body-the-census-refuses-finishes, two-shells-that-touch-along-an-edge-of-one-carrier-refuse-as-spheres-that-meet]
---

Found by the review of PR 12196, 2026-12-29.

## What

`(A ∖ B) ∪ (B ∖ A)` is solids that touch along the two cut edges, which a union
may be (`crates/topo/README.md`, tier 3). It builds, with the right volume, and
passes tier 3. `validate_pseudomanifold` (tier 3′) with the operation's own
contacts does not pass it.

Read at 1e-9 on a ball of radius 1 at the origin and a rod of radius 0.4 along
`z` with its axis at `x = 0.3`, whose cuts are fitted splines:

- **The operation records the touch at its two vertices, and not along its two
  edges.** `contacts()` holds two rows, each a pair of vertices.
- The census has no answer for the edges: `CensusUnsupported`, cause
  `Meeting(MeetUnread(Unsettled(Exhausted)))`, on each of the two pairs of
  copies. So the missing record is not reported as missing.
- Nor for the faces beside them: `NonPlanarTrim` on four pairs, and
  `MayOverlap` on four pairs of faces and two pairs of solids.

The review also saw `UnrecordedContact { EdgeEdgeOverlap }`, and the same at
conic edges, where main builds the body without PR 12196. There the census can
read the two edges, so it reports the record missing. Its poses were not kept,
and the conic case is not run again here.

## Cure

Two parts, neither prototyped:

- The operation knows the two edges are one: `sectors::one_segment` answers it,
  by the glue's record where they are fitted. It should record the edges'
  overlap as it does the vertices'.
- The census then confirms a record between two copies of one fitted edge from
  what cites it, or by the section, since the walk of two such curves exhausts
  its budget.

## Done when

The union above, in both orders and at 1e-6, 1e-9 and 1.37e-12, passes tier 3′,
and so does one whose cuts are circles. The rows of
`crates/sweep/tests/a_body_cut_by_a_rod_combines_again.rs` then ask it.
