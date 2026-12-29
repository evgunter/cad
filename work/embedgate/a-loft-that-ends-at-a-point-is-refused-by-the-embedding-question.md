---
id: a-loft-that-ends-at-a-point-is-refused-by-the-embedding-question
kind: issue
title: A loft that ends at a point is refused by the embedding question
status: open
opened: 2026-12-29
priority: P1
cost: M
---

## Finding

LOFTMATCH's orchestrator reports (a comment on PR 12116, 2026-12-29) that main's
finish passes every loft built to a single point in a scratch build, and that
`topo::clearance::embedded` on main of that day refuses every one at v-degree 1:
pyramids over a square, a triangle and a concave L, and cones on and off their
axis. Some run out of the 65,536 pairs, and some are `Uncertified`, `Departure`.
Not run by this program yet.

Ev asked for such lofts
([the loft's own row](../loftmatch/a-loft-cannot-end-at-a-point.md), PR 12194).
The finish on main doesn't ask the embedding question, so it doesn't stand in
their way today. The at-rest gate will ask it of every body, so it must not land
while it refuses these.

## What is known

- **Two walls on one strut that both come to the point.** PR 12116 reads a spline
  wall that comes to a point beside its neighbour, where the wall's last net row is
  one stored point. Its unit rows part two such walls. No built body was asked.
- **Walls that share the tip alone**, as the opposite faces of a pyramid do. Whether
  a reading takes them there is not known.

## Next

A table by body, on main with PR 12116: verdict, splits, and the pair and arm that
refuse. The bodies are built by the probe on the branch
`analysis/design-fork/loft-to-a-point` (`B-probe.patch` or `C-probe.patch`). Then
the mend, if one is needed.
