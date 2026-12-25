---
id: the-planner-walks-a-closed-edge-pose-the-pierce-refuses
kind: issue
title: The vertex-vertex planner walks a closed edge's lone-vertex pose that the pierce refuses: two policies for one pose
status: open
opened: 2026-11-16
priority: P2
cost: M
---

Found by the review of PR 7008 (2026-11-16).

At a closed edge's lone vertex with a germ along it
(`StrutFacing::ClosedEdge`) the edge key names no half, and the two
callers do different things:

- The vertex–vertex planner (`crates/topo/src/boolean/insert.rs:2049`)
  gets `None` from `strut_faces_first` and walks the germs
  (`walk_faces_first`).
- The pierce (`crates/topo/src/boolean/vtxfac.rs:1392`) asks
  `strut_at_closed_edge` and refuses `CurvedBooleanUnsupported`.

That is two policies for one pose. Neither is checked: no row reaches the
pose (`a-strut-pose-row-with-an-oracle-independent-of-the-tip`, merged below).

**The reviewer's doubt, at a wrap tip.** `strut_facing` answers
`PlusFirst` at a wrap edge's tip whenever a germ runs along the wrap edge
(`insert.rs:2365`), on the argument that a germ along it is met first
beside the arrival and last beside the departure. But where the run holds
the tip's one real half, `run_site` gives the tip `TipSide::Other`
(`crates/topo/src/star.rs:403`), so the run's start germ may lie beside
the departure instead. Base (before PR 7008) refused there and head
builds. No row reaches the pose either way.

## Done when

The pose has one policy, read by both callers, and the wrap-tip facing is
checked against a row that reaches it.

## Merged from `a-strut-pose-row-with-an-oracle-independent-of-the-tip` (2026-12-24)

The row both policies need: one that reaches a strut at a closed edge's
lone vertex with a germ along it, with an oracle independent of the
star's tip (`crate::star::Site::tip`), so that an answer there can be
checked. None does today: a section along a closed piercing edge puts
the whole edge on the pierced face. With that row the pierce's refusal
(`boolean/vtxfac.rs`, which states the gap in a comment) can be lifted
or argued, and the planner given the same answer.

## The pierce's pose is reached (2026-12-25)

A ball combined with a part cut from it reaches the pierce's refusal. The
ball has radius 1, its centre at the origin and its poles on `y`. A brick
whose face is `x = c` cuts it into a near part (the ball less the brick)
and a far part (their intersection). At `c` = −0.4 and −0.999 the rim is one
closed edge with one vertex, inside the whole ball's face, and these refuse
`CurvedBooleanUnsupported { kind: Sphere }` at the strut, at ε 1e-6, 1e-9
and 1.37e-12: the ball less its near part, the ball met with its far part,
and the ball less its far part. At `c` = 0, 0.3 and 0.9 the rim meets the
ball's wrap edge, and all three build.

The oracle that does not read the tip is the volume: the far part is the
cap `π h² (3 − h) / 3` with `h = 1 − c`. No row pins the refusal yet. The
planner's side is still not reached.
