---
id: main-red-a-rim-arc-beside-a-bent-spline-wall-stops-describing-its-rim-edge-at-tube-transversality
kind: issue
title: Main red (slow set): a rim arc beside a bent spline wall stops describing its top-disc edge at the tube transversality straddle
status: open
opened: 2026-12-13
priority: P1
cost: M
---

Red on a clean checkout of `origin/main` at `0d4a962126` (2026-12-13),
slow set, ε 1e-9, CI's test profile:

`sweep` `a_rim_arc_on_a_cylinder_beside_a_spline_wall::a_rim_arc_beside_a_bent_spline_wall_is_taken_on_the_cylinder`
fails at `crates/sweep/tests/a_rim_arc_on_a_cylinder_beside_a_spline_wall.rs:153`
after 334.7 s:

```
as read: the union stops describing the edge EdgeKey(11v3) it minted on
the top disc and a tube wall: Err(EdgeUndescribed { edge: EdgeKey(11v3),
failure: Intersection, cause: Some(DescriptionUncertified { edge:
Keyed(EdgeKey(11v3)), error: Escalated { check: TransversalityTube,
sample: 4294967295, cause: Indeterminate { margin: MarginDiag(Enclosure
{ lo: -2.681635698093112e-5, hi: 5.075800286864262e-7, .. }), .. band:
Band { zero: 1e-9, escalate: 1e-8 }, predicate:
Some("ssi_tube_transversality_straddle") } } }), fitted: false })
```

The row asks for the same `EdgeUndescribed` on the same edge, but with
its cause the plane × spline certificate's
`PlaneNurbsRefusal::TubeStraddles` (the `straddles` matcher at
`:142`); main's cause is an `Escalated` `TransversalityTube` check at
`ssi_tube_transversality_straddle`. So the union refuses the same edge
by a different path: either the row's matcher is stale (the refusal
moved to the SSI tube's transversality check), or the description now
takes a route that reaches the escalation before the plane × spline
refusal. Not diagnosed.

Also red on `boxfinish/fillet-radials` (PR 9119) and on its base
(constructed-loop's tip `a8b282678f`), so not that branch's. The
earlier row on this test,
`main-red-a-rim-arc-beside-a-bent-spline-wall-escalates-pierce-curvature`,
is closed (2026-12-09); `ssiedge/a-plane-nurbs-description-that-refuses-tube-straddles-spends-ten-minutes`
(open) is about the same certificate's cost and may share the cause.
Found by BOXFINISH while reading its sweep reds for the fillet-radials
unit.
