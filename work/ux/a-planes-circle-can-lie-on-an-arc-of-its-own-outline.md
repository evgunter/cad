---
id: a-planes-circle-can-lie-on-an-arc-of-its-own-outline
kind: issue
title: the circle a plane is drawn as can lie on an arc of the face's own outline, as a gear's root
status: closed
priority: P3
cost: E
refs: [9810]
opened: 2026-12-23
branch: ux/planes-drawn
pr: 10158
closed: 2026-12-23
---

A flat face's plane is drawn as a circle about its middle
(`crates/viewer/src/marks.rs`, `clear_radius`): midway between the outline and
the nearest hole, or `PLANE_INSET` (0.8) of the reach where there is no hole. A
face with no hole whose outline itself has an arc about its middle at 0.8 of
the reach, as a gear's root circle or a stepped cam, gets its circle drawn on
that arc. A mark is to lie on no edge of the part it is about.

## Fix

Choose the radius against the arcs of the outline as well as the holes. The
outline's own points are at slightly different distances from the measured
middle, so "the next edge inside" needs to tell an inner arc from the same
circle read a little nearer.

## Closed (2026-12-23)

PR 10158. The circle takes the radius nearest its usual one that stands clear of whatever runs round the middle of the face.
