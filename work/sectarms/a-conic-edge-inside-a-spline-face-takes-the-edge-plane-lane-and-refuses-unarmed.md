---
id: a-conic-edge-inside-a-spline-face-takes-the-edge-plane-lane-and-refuses-unarmed
kind: issue
title: A germ along a conic edge of an analytic solid inside a spline face takes the edge-plane lane, which cannot cut a spline wall
status: open
opened: 2026-12-14
priority: P2
cost: M
refs: [the-join-reads-a-spline-implicit-section]
---

Filed by the `sectarms/join-retire-plane-wall` lane (2026-12-14) from
its sweep of the join's plane lanes for a spline wall. Read from the
code; no row reaches it yet.

## What

`topo::boolean::join::germ_branch` sends a germ along a curved edge of
one solid to its own plane unless the pair is a plane and a spline wall.
A cylinder's, sphere's, cone's or torus's circle edge lying inside a
spline face of the other solid therefore names no component of the
pair's carried section (`SectionPick::Only`), the pair has no kind arm
(`kind_arm` is `None` for any spline pair), and the join's `edge_lane`
takes it as `GermLane::EdgePlane` with the spline face as the holder.
That lane cuts the holder by the edge's plane (`split_curve`), and
`chord_join::wall_section` arms no spline wall, so the join refuses
`JoinError::SectionUnarmed { divided: Nurbs, .. }`. A spline edge
inside an analytic face has no conic frame and refuses
`CurvedBooleanUnsupported` in the same dispatch.

## What it needs

A witness row (a revolved part whose rim circle lies on a lofted wall),
and then the same reading the plane × spline pair takes: an edge germ
of a pair the table carries on a spline pose rides its foot's
component, where the edge-plane lane cannot cut the holder.

**2026-12-28, PR 11972.** Still so. An edge's germ now rides the pair's section on
every pair whose section has a closed form (`rides_its_edge`), and a spline wall's
against a curved face is marched. In a count over pairs of kinds no edge that lay on
a lofted wall reached its germ's mint: all 96 operations refused earlier, most as
`SplineCrossingUnsettled`.
