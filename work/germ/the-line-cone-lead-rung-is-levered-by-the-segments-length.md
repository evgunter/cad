---
id: the-line-cone-lead-rung-is-levered-by-the-segments-length
kind: issue
title: The line × cone lead rung is levered by the segment's length, so a short edge reads as generator-parallel about ±15° off one
status: closed
opened: 2026-10-06
priority: P3
cost: M
refs: [4135]
closed: 2026-12-27
pr: 11982
branch: boxfinish/a-line-parallel-to-a-cones-generator-has-its-root
---


Left by the last fix pass of PR 4135 (the cone root lane), from its
second review (r2 m-2).

## What

`line_quadric::line_cone_roots` decides `line_quadric_cone_lead` on
`Margin::levered(A/|dir|², L)` (`crates/topo/src/boolean/reduce.rs:3879-3882`),
`L` the segment's length (`reduce.rs:3878`). On a short edge the lever
is small, so the rung reads a line well off any generator as
"parallel to a generator" and answers `Uncertain`.

Measured by r2: at scale 1e-3 and ε 1e-6, 13 of 240 random sweeps
escalate `line_quadric_cone_lead`, at a margin of 6.36e-6 = `A·L` — `A`
about 0.06 on a 0.1 mm edge, roughly ±15° of direction.
`geom_brep::quartic::quadratic_roots` (`crates/geom-brep/src/quartic.rs:28`, read at `reduce.rs:3903`)
is stable at small `A`, so the lever is the rung's, not the solve's.
The filing `a-line-parallel-to-a-cone-generator-…` describes the
degeneracy itself, not this lever.

## The fix owed

A lever that measures the turn off a generator in the units the band
speaks (a length the roots move by), not the edge's length, with a row
of short edges at scale 1e-3 that answer and stay right.

Moved from APEX to GERM on 2026-11-02, by `git mv`, when APEX merged into GERM: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so GERM, GERMCERT, ROOTS and APEX came in under one budget.

## 2026-11-20: the ray reads this rung too (`germ/line-cone-one-rule-set`)

`bool_ray_cone_lead` is retired: the point-in-solid ray reads
`line_cone_roots` over its line's run inside the ball holding the face,
so this rung is now both callers', levered by the run's length (an
edge's span; twice the face's reach for a ray). An edge's lever is
unchanged, so the short-edge refusal stands; a fix here now moves the
ray's grazes too.

## Closed 2026-12-27

An edge is asked first whether it goes one way across the cone (`line_quadric::one_way`), and the lead only where
it is not shown to. A tenth-millimetre edge across a cone of a millimetre's size at ε 1e-6, up to 15° off a
generator's direction, has its root (`a_short_edge_near_a_generators_direction_has_its_root`).
