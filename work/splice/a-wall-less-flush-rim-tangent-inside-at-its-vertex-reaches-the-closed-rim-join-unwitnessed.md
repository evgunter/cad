---
id: a-wall-less-flush-rim-tangent-inside-at-its-vertex-reaches-the-closed-rim-join-unwitnessed
kind: issue
title: A wall-less closed rim (ellipse, spline) lying flush in a partner face, tangent inside at its vertex, reaches the closed-rim join with no witness now that stands_on is gone
status: open
opened: 2026-12-07
priority: P3
cost: M
---

Filed by SPLICE (`splice/sense-free-coplanar-overlap`, PR 8706's fix pass), from the second reviewer's m4.

## What

PR 8706 deleted `boolean/join.rs` `stands_on`, so `closes_at_its_site` takes a closed rim at a boundary vertex of any planar face it lies in, whatever the two faces' facing. The aligned flush rim that measured the lift is a circle (`sweep` `a_closed_conic_in_the_partners_face::a_rim_flush_in_its_partners_top_tangent_inside_builds_or_meets_a_pinned_limit`), whose wall reads the coplanar tops' overlap (`sectors::bounds_overlap`). An ellipse or spline rim has no wall (`carrier_distance::wall`). Its tops' overlap is read one order down by `crescent` for an ellipse, and not at all for a spline. Its section then reaches the same closed-rim join path, and no row has built that pose.

## Owed

The pose with an ellipse rim (and a spline rim, where the profile door builds one) lying flush in its partner's top, tangent inside at the rim's one vertex, every op in both orders, at rest and turned. Each cell either builds its closed form or refuses typed, and is pinned as it does.
