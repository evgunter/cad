---
id: a-bowl-and-a-thin-flared-ring-on-its-rim-refuse-at-the-pierce
kind: issue
title: A half ball and a flared ring on its rim refuse CurvedPierceUnsupported where the flare is thinner than about a seventh of the ball
status: open
opened: 2026-12-24
priority: P2
cost: M
---

A half ball of radius `s` below a plane, and on its rim a body whose wall is a torus of tube
radius `ρ` leaving the rim smoothly and flaring outward (`bowl` and `bell` of
`crates/sweep/tests/a_body_on_a_rods_cap_glues_as_its_rim_reads.rs`). Of 60 drawn pairs at
`f64`, sizes and places drawn, both operand orders:

| `ρ/s` | |
|---|---|
| 0.104, 0.115, 0.120, 0.123, 0.144 | `CurvedPierceUnsupported`, both orders |
| 0.175 to 1.95, 55 pairs | builds, the volume the two volumes' sum |

`s` ran from 0.02 to 16 among the five, so it is the ratio and not the band. The refusal says
that an edge of the bell touches or crosses the ball away from its edges. Which edge, and
which reading, was not traced.

Found by PR 10819's draws. Main refuses the same five.
