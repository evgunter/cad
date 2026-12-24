---
id: a-brick-edge-on-a-closed-spline-walls-seam-or-beside-it-refuses
kind: issue
title: A pocket in the side of a closed spline barrel refuses three ways as its brick's edge stands on the wall's seam, beside it or a little off
status: open
opened: 2026-12-24
priority: P0
cost: M
---

The solid is a straight barrel of one closed spline wall, radius about 1,
z = 0 to 1 (`topo::test_support::barrel_solid(&straight_barrel(), (0.2,
0.7))`), whose seam is the generator through (1, 0). The tool is a brick
that makes a pocket in its side: x 0.7 to 3, y from `y0` to 0.3, z 0.3 to
0.7. On main 1ac9d0096e, alike at ε 1e-6 and 1e-9, and at 1.37e-12 for the
first two:

| `y0` | `subtract` | `intersect` |
|---|---|---|
| 0 | `SplineCrossingUnsettled { operand: B, face_of: A, why: Floor }` | the same |
| -0.01 | `Join(BooleanJoin(UnpairedLooseEnds { count: 4 }))` | the same |
| 0.02 | `Escalated { decision: LeverArm(Seam), margin: Invalid }`, predicate `WedgeRead::Arm` | builds, tier 3 |

At `y0 = 0` two of the brick's straight edges pierce the wall on its seam.
At -0.01 the brick's lower face crosses the wall beside the seam and the
pocket runs over it. At 0.02 the pocket is clear of the seam, and only the
subtraction refuses.

These are not the crossing of a spline **edge** at its own knot, which
builds since PR 10365: the edge here is a line and the wall the spline.

**They are three causes.** The barrel is the same every 22.5°, so the brick
turned by that much stands on an ordinary knot instead of the seam. Turned,
all three poses answer alike: `intersect` builds and `subtract` refuses
`LeverArm(Seam)`. So that refusal, the third row's, is the pocket's at any
place on the wall: `subtract` keeps both of the wall's faces, and the edge
between them, a generator of the one wall, is read again
(`an-edge-between-two-faces-of-one-spline-wall-refuses-when-an-op-re-reads-it`).
The first two rows are the seam's.

**`y0 = 0`** meets these stops in turn:

1. the crossing: the state walk ended at the seam. It now reads across it
   (`crates/geom-brep/src/curve_face/spline_face.rs`, `Cover`);
2. the crossing's place in the face's trim, whose window was clipped at the
   seam. `Trim::windows` no longer clips it;
3. `NormalAtSplineCrease`: `chart_normal_at` calls every closed seam a crease
   (`splice/a-closed-charts-seam-continuity-has-no-home`). The refusal
   stands here;
4. with that read, `GermSectionUnbuilt { why: Carry(PadsMeet { gap: 0.0,
   stop: Work }) }`: the brick's lower face cuts the wall along its seam. Not
   traced.

**`y0 = -0.01`** has no crossing on the seam; its section runs over it. Not
traced.
