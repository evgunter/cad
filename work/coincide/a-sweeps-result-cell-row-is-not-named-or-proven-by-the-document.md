---
id: a-sweeps-result-cell-row-is-not-named-or-proven-by-the-document
kind: issue
title: A partial revolve's coplanar-caps row names result cells, which the document layer neither names nor proves
status: open
opened: 2026-11-03
refs: [editor-core-cannot-name-a-partings-result-cell-row, a-v-ring-keel-on-a-blocks-face-refuses-naming-its-corner-copies, a-keel-along-a-revolved-cylinders-ruling-refuses-at-the-revolves-seam]
priority: P2
cost: M
---


A half revolve's two caps are one plane, decided from the turn's value:
`sweep::revolve` now leaves them on one surface record and returns the
decision's row in `RevolvedKind::Partial`'s `closing_merge.caps`
(`crates/sweep/src/revolve/partial.rs` `finish_partial`, handing the
smooth verdict it reads on the axis edge to
`topo::Body::one_record_across`). The row's cells are `RowCell::Result` faces:
a sweep has no input body to key them in. `editor-core` reads no such
row: `emit_sweep.rs` ignores the field, and `coincide::name_rows` holds a
result cell `unreachable!` ("the at-rest census is the only producer of a
result cell"), so the `unproven-coincidence` lint never sees a revolve
whose caps hold only at θ = π. The document layer wants a name for a
sweep's output cell in a row and a prover rung for it (the caps are
`plane(frame, θ)` and `plane(frame, 0)`, one polynomially at no θ but π).

## Read 2026-12-26 (nothing run)

The gap stands, and the description of it has moved:
- `topo::RowCell` has no `Result` variant now (`Input` and `Tool` only), and
  `coincide::name_rows` no longer has the `unreachable!` for one.
- `sweep::ClosingMerge::caps` is an `Option<topo::OwnRow>`. The document layer
  can name an `OwnRow`: `coincide::name_made` does, for what
  `reading_made` (`eval/wire.rs`) hands it.
- Nothing in `editor-core/src` reads `closing_merge`. The `Partial` arm in
  `names/emit_sweep.rs` drops it under `..`.

So naming is no longer the obstacle. What is: by `ClosingMerge`'s docs both
cells of that row name the one merged cap, and the name table gives that face
one name (`RevolveCap(MeridianEnd::Start)`). Passed through `name_made` as it
is, the row would say that a face is one with itself, and the first rung would
likely prove it, which hides the finding. The row needs to say "start cap" and
"end cap" as two constructions before it is worth recording.
