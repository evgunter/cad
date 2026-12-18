---
id: chain-shape-random-two-arcs-on-one-circle-by-grid-coincidence-outlast-the-redraws
kind: issue
title: chain_shape_random: two arcs on one circle by grid coincidence outlast joint_agrees's eight redraws, so about 4% of effort-50 runs red on a corner the shape reads right
status: open
opened: 2026-12-18
priority: P4
cost: M
---

Found by the review of PR 9566 (`profile/chain-shape-closing-arrival`),
and reproduced on that branch merged with `origin/main` `d660c52920`.
At `CAD_FUZZ_EFFORT=50`, about 4% of `chain_shape_random::` runs go red
in `a_chains_shape_walks_what_its_replay_walks`
(`crates/profile/tests/chain_shape_random.rs`, the "the shape says
piece {k} continues" panic in `compare`, near :751). The red comes from
the loop check `joint_agrees` (near :438), not from `path_joint_agrees`.

Two seeds, each red at effort 50:

    CAD_FUZZ_SEED=0x4228c3939b025845 CAD_FUZZ_EFFORT=50
    the shape says piece 3 continues the one before it (false), against
    the replay's construction: [false, false, false, false, false] (Loop):
    [Angle(0.0), At(5, -4), ArcFilletArc { spec: Sweep { r: 2.363037796694517,
    side: Right, angle: 2.0075490551986594 }, radius: 0.8562319062667607,
    spec2: Center { c: (-2, -3), winding: Ccw, target: Point(-3, 3) } },
    Tangent, TangentArcTo(Point(4, -2)), LineTo(Start)]

    CAD_FUZZ_SEED=0xcbeaee32694ea2b2 CAD_FUZZ_EFFORT=50
    the shape says piece 0 continues the one before it (false), against
    the replay's construction: [false, false, false, true, false, false] (Loop):
    [ArcFillet { spec: Center { c: (-2, 0), winding: Ccw, target: Point(1, -3) },
    radius: 0.3368205297919399 }, Toward { dx: -1.0, dy: -0.5 },
    FarEndTo(1, 2), FilletArc { radius: 1.0138413472501424,
    spec: Via { q: (1, 3), target: StartArriving } }]

In the first, the tangent arc's target `(4, -2)` lies on the circle of
the `Center` arc before it (centre `(-2, -3)`, radius² 37, as is
`(-3, 3)`), so the tangent arc runs on that circle by value. In the
second, the closing `Via` arc lands on the first arc's circle (centre
`(-2, 0)`). The shape is right to call both joints corners: no verb
there constructs the second arc onto the first's circle. The grid
(`pt`, 11 × 11 integer points) makes such coincidences common, and
`joint_agrees` dispels one by redrawing the chain's values `REDRAWS`
(8, near :299) times, calling the joint a miss only where every redraw
that replays to the same pieces keeps the two arcs on one circle. For
these chains that is about 1% of the rng states the redraws start
from, so a long run meets one. The reviewer saw `0xcbeaee32694ea2b2`
fail the same way on the PR's base, so this predates that PR.

At effort 1 a gate runs about a fiftieth of an effort-50 run, so a gate
meets this about once in a thousand runs; a red there reads as a shape
defect when it is the check's.

**What would close it.** A redraw that cannot keep a grid coincidence:
redraw off the grid (`redrawn` uses the generator's `pt`, so the
redraws share its coincidences), or redraw only the values the joint's
two arcs read; more redraws only shrink the rate. Then pin both seeds'
chains as fixed rows that the check passes.

