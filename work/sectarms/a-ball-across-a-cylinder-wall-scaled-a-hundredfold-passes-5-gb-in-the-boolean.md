---
id: a-ball-across-a-cylinder-wall-scaled-a-hundredfold-passes-5-gb-in-the-boolean
kind: issue
title: the ball across a cylinder's wall scaled x100 and x1000 passes 5 GB in the boolean and is killed before any op returns (one report, unreproduced)
status: open
opened: 2026-12-04
priority: P2
cost: M
---


Filed by TESSLANE's unit `a-sphere-or-torus-face-a-spline-section-bounds-meshes`
(PR 8033) from one of its two reviews, as reported. It is on this slate
because the pair's section is a fitted loop of two quadrics; the site
inside the boolean was not found, so the owner may be another of
`crates/topo/src/boolean/*`'s programs.

## Reported (one reviewer of PR 8033, on its frozen head `ffec9dcd479b`, main at `cff2be1fe6`)

The wall pose of `crates/mesh/tests/quadric_pair_sections.rs`
(`cylinder_and_ball(s)`: a cylinder of radius `0.5·s` against a ball of
radius `0.3·s` centred `(0.5·s, 0, 0)`), built at `s = 100` and at
`s = 1000`: the process passes 5 GB resident inside the boolean and is
killed by the container before any op returns.

## Not reproduced

The other reviewer built the turned ball × cylinder at ×1000 and it built
and meshed. The unit itself did not run either scale. Two things to hold
beside the report: `quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale`
builds this pose's intersection at `s = 0.01`, 1 and 100 and passes on
main at `080fefddfe` (576 of 576 of `mesh` with its slow set), which is
the intersection alone and after PR 8040; and on that head's base, before
PR 8040, a default-scale body at ε 1e-12 held 5.1 GB resident in the
boolean (three at once were killed by the memory cgroup), so the report
may be that cost at a larger scale and may be gone with PR 8040. Neither
was checked against the reported ops.
