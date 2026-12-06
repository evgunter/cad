---
id: a-path-sweep-refuses-a-section-touching-a-turns-axis
kind: issue
title: path_sweep refuses a section that touches a turn's axis: the pinned vertex has no chain-side carry
status: open
opened: 2026-12-05
priority: P3
cost: M
---


## Finding

`sweep::path_sweep` refuses with `PathSweepError::TouchesAxis`
(`crates/sweep/src/path_sweep.rs`, `slabs_of`, from
`revolve::leg::TurnLeg::pinned` in `crates/sweep/src/revolve/leg.rs`)
when a profile vertex lies on a turn leg's axis. The partial revolve
builds that case on its own: the vertex is pinned, and there is no strut
there. In a chain, though, the pinned vertex would have to be carried
across the joint into the next slab's ring, and the next slab's strut
would start from a vertex the turn never moved. That carry is not
written, so such a section refuses loudly rather than building.

Signed (PYDOOR chain-sweep lane, PR 8475).
