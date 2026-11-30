---
id: boolean-error-names-the-entities-it-cites
kind: issue
title: BooleanError has no accessor for the faces, edges and points it cites, and NaryRefusal's side is not tagged
status: open
opened: 2026-11-30
priority: P1
cost: M
parent: a-failed-boolean-hides-its-operands-and-marks-no-failure-site
---


Kernel half of the failed-boolean site (Ev, PR 7761). Many
`topo::BooleanError` variants carry a site in operand-local keys
(`CurvedBooleanUnsupported { operand, face, .. }`, `DegenerateTorus`,
`PoisonedCarrierDatum { pair, .. }`, ...), but nothing returns them
uniformly. Wanted: an exhaustive `BooleanError::site()` (no catch-all
arm) answering the cited entities as `(Operand, FaceKey | EdgeKey |
VertexKey)`, plus an optional point on a cited entity, in the operands'
computing frame, where an entity alone does not say where; `NaryRefusal`
tags each key by its side (a member index, or the fold's accumulated
body). Whether a section-graph or result vertex cites the operand
entities it lies on, or a point, is decided per variant: entities first.

Ground: `crates/topo/src/boolean/` is claimed by many programs (see
`work.py territory`); this row sits here as the blocker of VGEOM's P1.
Announce on the owners' logs before landing.
