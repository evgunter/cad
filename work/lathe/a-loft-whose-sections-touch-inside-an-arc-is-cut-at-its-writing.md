---
id: a-loft-whose-sections-touch-inside-an-arc-is-cut-at-its-writing
kind: issue
title: A loft whose two sections touch at a point inside an arc builds only where that point is a joint of the arc's writing, and there its wall is cut at every joint
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `lathe/loft-exact-wall`, which made a lofted arc one wall.

## Finding

Two half discs, the second turned about the line through the top of the arc,
touch at that top and nowhere else. The kernel writes a half turn as two
pieces that join there, the loft cuts the wall at the joint, and the point is
a corner of the two walls with no strut
(`pinned_corners_build::a_pinned_sub_arc_joint_builds_as_a_pinned_corner`).
Were the point anywhere else on the arc, the stacking door would refuse
`SectionsTouch`. So whether the loft builds depends on where the kernel put a
joint, which is no part of the shape (DESIGN `[intrinsic.contingent]`).

As one wall the arc would pinch to a point inside its own chart, so
`skin::body_walls` keeps today's cut wall for such a segment: at every joint
of it, and over the sections' weighted control points.

## What it would take

The touching point is a strut of zero length, at a place that both sections
have. LOFTMATCH's match (`work/loftmatch/plan.md`) can already put a strut
inside a side. Where the author's match has one there, the wall is cut there
by the match, exactly, wherever on the arc the point is. Where it has none
the loft should refuse `SectionsTouch`, naming a strut there as the lever, at
a joint as anywhere else. Then `JointEscalated`, `PinnedSite::Joint` and the
stacking door's joint classes go.
