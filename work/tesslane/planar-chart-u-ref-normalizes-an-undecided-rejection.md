---
id: planar-chart-u-ref-normalizes-an-undecided-rejection
kind: issue
title: the planar chart frame's u_ref normalizes an undecided rejection
status: closed
opened: 2026-10-01
priority: P2
cost: E
pr: 9073
closed: 2026-12-13
---


## What

`crates/mesh/src/planar.rs` (the planar chart frame, ~:382) takes
`u_ref = far.reject_from(normal).normalize()`, where `far` is the
boundary vertex farthest from the frame origin. The rejection's
length is not decided: a face whose vertices all lie within the band
of the origin, or whose farthest vertex sits along the normal, gives
a residual that is zero (poison through `reject_from`'s 0/0) or in
the band (a definite direction made of rounding).

`f64` only, and the tessellator may refuse such faces earlier; this
filing did not build a fixture, so the reachability is unmeasured.

## Shape

The Gram–Schmidt step, decided: `UnitVec3::new` on the rejection (or
`RigidMotion::from_aim_and_reference` against the normal) under a
tessellation K name, refusing typed. Found by the
`linalg/decided-not-minted` sweep's second pass, which looked for
`reject_from(…).normalize()` after the first pattern
(`- a * a.dot(x)).normalize()`) could not see the helper spelling.

## Moved to TESSWALK (what the walk and the lanes decide: structural premises, and readings taken off undecided numbers) (2026-10-28)

Cut out of TESS by its semantic-seam split (`work/README.md`, Track size) when TESS measured 146 budget points against 30. Moved by `git mv`; the id and body are unchanged.

Moved from TESSWALK to TESSLIE on 2026-11-20, by `git mv`, when TESSWALK merged into TESSLIE: TESSWALK held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one TESSLIE carries.

## Closed (2026-12-13): dissolved by CHORD's PR 9073

`planar.rs`'s chart frame no longer normalizes a rejection by hand. It builds the triple with `RigidMotion::gram_schmidt(origin, width, far, CHART_FRAME, band)` (`crates/mesh/src/planar.rs:448`). The rejection's length is decided under the run's band, through the K funnel `tess_chart_frame`. A loop whose residual is zero or in band refuses typed with `TessellateError::OuterLoopEnclosesNoArea`, witnessed by `planar.rs`'s `a_loop_with_no_width_refuses_at_its_frame` (near-collinear, exactly collinear, coincident and denormal loops). This was CHORD's row `tessellation-chart-frame-is-a-hand-rolled-undecided-triple`, which closed with 9073. (TESSLIE orchestrator)

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
