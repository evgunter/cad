---
id: a-blend-round-an-outside-corner-reads-nothing-in-the-corners-wedge
kind: issue
title: A fillet or chamfer that turns round an outside corner builds a body that crosses itself where a feature stands in the corner's wedge
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P1
cost: M
branch: bypiece/made-cells-blend
---

## Finding

On main at `a76b68e929`, at f64. Two edges that turn round an outside corner,
blended at 0.1 by one request:

- an L's two top edges at its inner corner, with a blind hole up from below
  that ends 0.015 under the top in that corner;
- a boss's two base edges, with a pin of the solid hanging into the fill at the
  corner.

Fillet and chamfer both built, and nothing was said. The hole and the pin run
through the new faces: the census of the finished body says `EdgeEdgeCross` or
`EdgeFacePierce`. A sealed void in the L's corner refused only at the gate
(`NotFinished`, `ShellWinding`). The same features beside the middle of an edge
refuse `FaceClearance` or `WhollyInside`.

Each band's reach ended at the plane of the other's wall
(`straight_reach` in `crates/sweep/src/blend/reach.rs`). At an outside corner
both bands run on past that plane to their mitre, so what lies past both walls
was in no reach and no face there was read. `past_turn_reach` covers that wedge
where a band goes round a circular rim, and two straight ones had nothing.

Another piece of the body in the same wedge was passed over in silence too,
which is how the review of PR 11151 found it.

## Built (BYPIECE, 2026-12-26)

What two straight bands take past both walls is a region of its own,
`round_turn_reach`: what lies in the cross-section of both. Pinned in
`crates/sweep/tests/what_a_band_adds_is_read_whole.rs`:
`a_feature_in_what_a_turn_takes_refuses`, at f64 and at Interval, and
`a_cube_in_what_a_turn_adds_is_said`.
