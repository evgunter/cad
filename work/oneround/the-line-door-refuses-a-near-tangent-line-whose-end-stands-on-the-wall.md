---
id: the-line-door-refuses-a-near-tangent-line-whose-end-stands-on-the-wall
kind: issue
title: the line door refuses a line near-tangent to a cylinder whose span end stands within the band of the wall, where it should find the end's meeting
status: closed
opened: 2026-12-19
priority: P1
cost: M
closed: 2026-12-23
branch: oneround/near-tangent-line
---



Filed by the conic-distance-walk lane (PR 9591, fix pass 3), from the second delta read's probe `zz_line_touch` (its Appendix A, on `oneround/review-conic-distance-walk-dbed6ff0` @ `d8a4863a2d`, `review/PR-9591/delta-report-2.md`).

## The finding

PR 9591 makes the pose place a touch by the end rule three ways, on every arm (`curve_face/pose.rs`, `reaches`, through `cross::place_by_runs`). Consider a straight line touching a cylinder at a slope of 1e-3 to 3e-2 off its axis (0.06° to 1.7°), with a span end within ε of the wall. The touch's run to that end hugs the wall past what `carrier_distance::run_within_reading` certifies within its budget (`RUN_BUDGET`, 64 pieces). So whether the touch joins the end is undecided, and the pose refuses with `Pose(Meter { rung: Kappa, row: "curve_face_end_run_budget" })`.

- **The probe:** 6,048 line/wall spans about a touch, walls of r = 0.01, 1 and 100 m, ε 1e-9 and 1e-8, each end 1e-3 ε to 1e3 ε from the wall.
  - Main answers 5,760 of them; PR 9591 refuses 1,226 of those 5,760.
  - Slopes 5e-2, 0.1 and 0.7 lose none. Line/sphere and circle/wall/sphere touches are unchanged.
- **Main's answers there were short of C5's end rule:** in all 1,226 an end stands within ε, with the run from the touch truly within ε.
  - In 978, main read the touch `Inside` with no meeting at that end.
  - In 248, main joined the touch to the one end whose run it certified.
- **Smallest body:** wall r = 1; line through (1, 0, 0) along (0, 0.0175, 0.99985); ε 1e-9; span from 2.5 mm before the touch (the end 0.99 ε off the wall) to 81 mm past it. Pinned as a refusal by `curve_face::pose_rows::a_near_tangent_line_trimmed_beside_its_touch_refuses_through_the_pose`.

## Why it is owed more than a refusal

*Corrected 2026-12-23.* This section said that a drafted edge, tangent to a cylinder and trimmed within millimetres of the tangency, refuses because of this run. It does not. A Boolean refuses a touch that the wall's face holds wherever the edge is trimmed, since the curved lane takes no such touch with no declared cover (`work/reachhold/an-uncovered-edge-tangent-to-a-fillet-at-the-curved-operands-vertex-refuses.md`). With the touch off the face, past the cylinder's rim, every op built before this item's fix as after it. So the refusal here is the line door's own, at `curve_face::pose` and `cross`, and no body is known whose result it moved.

The refusal is sound, but it should not stand for good. The run's certificate fails on a hugging line: at slope 1e-3 it does not certify a run whose far end is 0.03 ε off the wall.

## What would close it

The line door should decide these ends and find the end's meeting, rather than refuse. Possible routes:
- a run certificate for a line against a wall from the line's own closed form (the distance is `s²t²/2r` along it, a quadratic in `t`), in place of the budgeted bisection;
- the touch's run read on the pose's own `Kappa` reading.

## Closed

By the first route, for every line on a plane, a cylinder or a sphere. The distance along the line is convex, so its ends and its nearest point decide the run (`carrier_distance::ConvexLine`). The smallest body's span answers the start's meeting. The 6,048 spans answer 5,760, each by the closed form; the other 288, at slope 1e-3 on a wall of 1 cm, have a touch whose own curvature is in the band's gap.

Readings move beside the touches. A crossing that hugs the wall to both ends of its span is no longer the near end's, since both runs are certified and C5 gives such a root to neither: `work/splice/an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out.md` has the two shapes. In the review's 131 body pairs (786 ops) no op moves between built and refused, and 16 pairs refuse with another variant.

A line on a cone has no run reading, and drops an end's meeting without a refusal: `a-line-beside-its-touch-on-a-cone-reads-no-meeting-at-the-end`.
