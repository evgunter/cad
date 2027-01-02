---
id: a-loop-that-starts-on-the-circle-of-anothers-arc-grazes-every-ray
kind: issue
title: A loop whose first vertex is on the circle of another loop's arc refuses, since every ray leaves at a crossing
status: open
opened: 2026-12-26
priority: P2
cost: E
---

Found by FACELOOP's U2 (PR 11597), by a union of two bored plates.

`point_in_loop` (`crates/profile/src/validate.rs`) counts the crossings of a
ray from the inner loop's first vertex. For an arc, `ray_crossings`
(`crates/profile/src/seg.rs`) takes both heights of the ray on the arc's
circle, and a height of zero is a graze before `arc_span` is asked whether
that place is on the arc. Where the vertex is on the circle, away from the
arc, one height is zero for every ray. So all sixteen graze and the profile
refuses with `RayCastingExhausted`, though no segment is near the vertex.

**Run:** a square plate, 2 by 2, with a hole of radius 0.5 at its centre, and
a disc of radius 0.8 about (1, 0) with a hole of radius 0.2, united. The disc
closes part of the square's hole, so its circle is an arc of the outline and
an arc of the hole that is left. Draw on the top face the face's outline and
that hole. The loops that a person draws the same way should refuse alike,
since the check reads no body; that was not run.

**The work.** Ask `arc_span` first where the height is not decided positive,
and refuse the ray only where the vertex may be on the arc itself. The two
loops are already known not to touch.
