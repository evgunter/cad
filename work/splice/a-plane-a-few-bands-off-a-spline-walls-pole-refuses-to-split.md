---
id: a-plane-a-few-bands-off-a-spline-walls-pole-refuses-to-split
kind: issue
title: A plane a few bands off a spline wall's pole refuses to split the body: the piece past the pole is in band, or the section's search runs out
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Measured in the review of PR 12176 and again beside it, release, ε 1e-9, on
main (`06d86624fc5`) and on that PR alike, but
for the figures on two walls, which are the PR's alone.

The body is an egg about 2.3 m tall and 2 m across, its axis on `z`, on four
walls, on two, or as a quarter. The plane is parallel to its axis and `k·ε` off
it, normal at 0° (along the meridian edges) or at 37° (between them).

| `k` | Answer |
|---|---|
| up to 1 | cuts, since PR 12176; main refuses `NoNormal` |
| 1.1 to 9 | `Reduce(SliverVertex)`: the pole is in band of the plane, which is right |
| 11, 20 | `Reduce(CrossingInsertion)`, `ParamSpan` in band at 5e-9: the meridian leaves the pole square to the axis, so it crosses the plane `k·ε` from its own end, and the piece of it that is left is in the band over its extent. On two walls, and at 37° on a quarter, also `WallSection(Unaccounted)`, a march whose step is in the band |
| 1000 | `WallSection(Spent)` after 20 to 35 s: `section_search_cells`, 200,000 spent; on two walls at 0°, `InnerLoop` after 40 s |

A quarter cut on the side where the plane clears the body answers.

The first kind is a short edge that the tolerance does not hold, and a refusal
is its answer unless the crossing may merge into the pole. The second is a
defect: a micron off the axis of a body of metres is no sliver, and the search
gives up beside the collapsed side, where the chart's speed goes to zero, or
finds a loop that is not there. A plane that a user places by hand meets it.

A plane that leans to stand as near a pole does the same
(`a-plane-that-leans-through-a-spline-walls-pole-refuses-to-split` is the one
through it).
