---
id: a-spline-walls-row-is-certified-as-an-edge-by-the-boundary-pass-not-a-structural-selector-arm
kind: issue
title: A spline wall's row against an implicit partner is certified as the edge by the boundary pass, not a Structural selector arm
status: open
priority: P3
opened: 2026-12-15
cost: M
design: true
---


PR 9337's ruling (Q2) asked that a spline wall's side row against an
implicit partner be certified as a structural edge, "beside" the form
two spline walls and two analytic walls already have
(`Structural::SharedRow`, `crates/geom-brep/src/certify.rs:4776-4781`;
C2's structural paragraph). PR 9418 (`sectarms/rimzero`) builds the
certificate without a new selector arm: the three readings (the row's
distance decided Zero, the wall's slope across it one-signed with a
margin) are the boundary pass's `Side` region at build, which also asks
that no exact branch read apart from it (`Pass::side_region`,
`crates/geom-brep/src/ssi/boundary.rs`) and limb 3's side arm at rest
(`side_stretch`, same file; `one_arc.rs` `side_piece`). Both read one
per-surface reader and one strip bound (`read_stretch_by`,
`strip_pieces`, `ends_short`), but the edge still resolves
through the residual witness and limb 3, not as `Structural`.

A `Structural` arm for spline × implicit would need tube-based cells in
`spline_implicit::listed()` and new match sites across the selector's
callers, for the same certificate. Decide whether that home is wanted:
it would name the row as structural in the description, where today
the description reads it as a residual edge whose tube is the side.
