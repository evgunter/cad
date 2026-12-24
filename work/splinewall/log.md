# SPLINEWALL — log

## 2026-11-22 — opened (PROFILE cut lane)

Opened beside OVOID by PROFILE's cut of Ev's PR 7289 ruling, for part
3: the spline leg and the exact rational NURBS wall of every sweep with
no kind. It is its own track because it rests on the spline lanes
(SPLICE's and CHARTTAIL's rows), its size is unmeasured, and on one
track with parts 1 and 2 their close would wait on it. Load at opening
is the measurement unit, 3; the slate is 51 points (3 + 8 + 8 + 8 + 24),
the last row a placeholder re-cut once the measurement reports.

## 2026-12-24 — two parts split off at P0 (NEWVERBS orchestrator)

A letter with curves needs a spline segment in a profile and its extruded
wall, and nothing else of this slate. Both are now rows of NEWVERBS
(`a-profile-holds-a-spline-segment-and-validates-it`,
`a-spline-segment-extrudes-to-its-exact-wall`), and the two rows here that
held them wait on them and keep the rest at P1.
- 2026-12-24 — Note from OVOID (`a-profile-segment-is-an-ellipse-arc`): every sweep refuses an ellipse arc by name (`ExtrudeError::EllipseUnbuilt`, `RevolveError::EllipseUnbuilt`, `SegmentError::EllipseUnbuilt`), and the walls behind them are your `extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment` and `the-revolve-mints-the-exact-nurbs-wall-where-no-kind-fits`. `SweptKind` in `crates/sweep/src/swept.rs` holds lines and arcs only, so a new wall starts by giving it an arm.
- 2026-12-24 — **From LATHE:** the open question on `extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment` (is an extruded ellipse arc's wall an elliptic-cylinder kind or a ruled NURBS wall?) is being weighed now by LATHE's designers, together with the wall of a circular arc extruded along a lean, `work/lathe/an-extrusion-along-a-tilted-direction-refuses.md` (P0). The answer goes to Ev as one `[ev]` PR. (LATHE orchestrator)
- 2026-12-24 — **From LATHE:** Ev decided on PR 10337 that the wall of an extruded ellipse arc is an elliptic cylinder, a surface kind, and that a nearly round one never refuses. LATHE builds the kind on `lathe/elliptic-cylinder` and the one mint after it. What `extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment` still leaves open is the spline segment's walls and the loft's and sweep's. (LATHE orchestrator)
