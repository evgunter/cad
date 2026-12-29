---
id: a-marched-component-is-left-out-by-its-sense-at-a-foot-not-shown-nearest
kind: issue
title: A marched section's component is left out by its direction at a foot that is not shown to be its nearest point
status: closed
closed: 2026-12-29
pr: 12102
opened: 2026-12-26
priority: P2
cost: M
---

Left by `a-marched-sections-branch-is-ranked-by-gaps-where-a-closed-forms-is-ranked-by-what-is-shown`.

`continuing_at` (`crates/topo/src/offset_derive.rs`) ranks a section's components by
what is shown of their distance. Before it ranks, it leaves out each component that
does not run with the old edge, and it reads that at the least of the feet found over
the component's knot spans (`passes_nearest`). A foot that stopped at the far side of
the right loop reads the loop as running the other way, so it is left out, and the
other loop is taken or the edge refuses (`NoBranch`).

Two things stand in the way of a wrong answer. A fitted loop has a foot in every knot
span, and all of them would have to fail at once. And three points of the edge must
name one component (`BranchesPart`). Neither is a proof. In 183 picks of moved edges,
in 14 of the sweep suite's bodies, at three ε, every foot was the nearest point by a
walk of 4000 steps, within the walk's own step.

What would close it: read the direction at a point shown to be nearest, or show for
each component left out that the whole of its near part runs against the edge.

## Closed

No marched component of a pair other than a plane and a cone is left out any
more: `continuing_at` ranks every one by what is shown of its distance. A plane
and a cone's branches are still told apart by their way (PR 12078). What it still reads at the least foot is which way a
component turns about the two surfaces, to run it as the old edge runs, and that
is the same all along a component, wherever the foot stopped.
