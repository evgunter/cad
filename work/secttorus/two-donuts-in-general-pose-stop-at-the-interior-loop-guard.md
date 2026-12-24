---
id: two-donuts-in-general-pose-stop-at-the-interior-loop-guard
kind: issue
title: Two donuts in general pose (placement 1) pass the result gate and stop at the interior-loop guard, which neither the surfaces' section nor the two faces clears
status: open
opened: 2026-11-10
priority: P3
cost: M
---


Filed by SPIRICARM's rotational-lane stage 3 (`spiricarm/rotational-lane-torus`),
which gave every trimmed torus face a volume lane.

## What

`crates/sweep/tests/germ_torus_components.rs`
`two_donuts_in_general_pose_pass_the_germ_mint`: the donut (`R = 0.6`,
`r = 0.2`) against itself moved to placements 1 and 3 of the germ row,
under ∪ in both member orders. Each run used to stop at the result
gate's volume on a torus face (`"ring on a torus face"`, `"torus trim"`),
which masked what lies past the gate. With the torus faces measured, the
gate passes, and each run now refuses at the crossings path's
interior-loop guard (`topo::boolean::ops` `interior_loop_verdict`,
raised after the gate):

```
CurvedPairUnsupported { op: Some(Union), site: InteriorLoopGuard, operand: A,
  face: FaceKey(3v1), kind: Torus, other_face: FaceKey(4v1), other_kind: Torus }
```

The section certificate (`topo::boolean::section_cert`) refuses a
torus × torus pair whose boxes overlap, so the guard cannot exclude an
interior loop there. Placement 2 builds. The row is pinned at the new
stop (`TORUS_PAIR`).

## Done when

The certificate classifies a general-pose torus × torus pair, or the
guard reads the pair's section the march already carried; the row moves
to a body held to an independent volume.

## What the two faces' reading changed

The guard also asks two implicit faces whether a loop can lie inside both
(`crates/geom-brep/README.md`, "What the boolean's *interior-loop guard*
asks"). Since then placement 3 builds in both orders, and so does the steep
rod below; each is held to a volume read line by line
(`crates/sweep/tests/common/donut_lines.rs`).

**Placement 1 still stops**, at 1e-9 (at 1e-6 it stops before, at a
pierce). All four pairs of its tube halves decline `Enclosed`, in 3.5 to
4.2 s each at opt 1: the sweep meets a critical point that it excludes and
cannot join to the rectangle's boundary. A grid of 96 by 96 walks no loop
inside any pair of the faces.

## The steep tilt meets the same guard on torus × cylinder

The half donut and a rod tilted 0.7 rad build under every op
(`the_steepest_rod_builds_under_every_op`,
`crates/sweep/tests/germ_tilted_rod.rs`). Their union stopped here: with
the half donut's torus wall measured (its spiric and its chords alike), it
passed the gate and stopped at the same guard on the torus wall × the rod's
cylinder wall (`CurvedPairUnsupported { site: InteriorLoopGuard, kind:
Torus, other_kind: Cylinder }`).

What still stops there of the rod's poses is tilt 0.5 at spins π/2 and 2.5,
where a loop of the two walls does lie inside both.
