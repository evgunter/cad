---
id: where-a-copy-stands-and-how-to-reach-the-world-is-unseen
kind: issue
title: nothing shows which space a body or copy stands in, that a graph selection does not place it, or the order of steps that brings two mated bodies into the world
status: dispatched
opened: 2026-12-18
priority: P1
cost: M
design: true
refs: [a-copy-moved-into-a-bodys-space-lands-inside-it, the-into-the-world-recourse-leaves-its-mate-held]
---


## Finding

Found by Ev mating a straight hollow tube to a hollow elbow in the viewer, in chat (2026-12-18). Ev was "still not succeeding at moving it into the world", and on
being told to select the placement: "i thought that's what i was doing,
because i had selected HollowTube by clicking on it in the graph, but i
guess not?". The editor said "into: the space of HollowTube 1": the
straight tube had been placed into the elbow's own space, not the
world, and nothing in the picture says so. Selecting a body in the
graph does not place it, and "Add to the product" then refused because
the product read the tube in the elbow's space ("only a placement
relates two spaces"). Switching "into" to the world held the mate
(`the-into-the-world-recourse-leaves-its-mate-held`). The order of
steps that ends with both bodies mated in the world was not
discoverable.

## Fix

Draw which space each body stands in (a tint or a badge per space, and
the world's own), and say on a placement which space it lands in before
it is committed. design: whether a new placement lands in the world
by default, and what one step takes two mated bodies into the world
together, are choices (the README, "A new body lands unplaced", and
`docs/DESIGN-FORK-LOG.md` row 261, Ev's approval on PR 6600, set
today's rule, so a change to that rule is an `[ev]` PR). Related:
`a-copy-moved-into-a-bodys-space-lands-inside-it`.
