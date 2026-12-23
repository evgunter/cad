---
id: a-nested-refusal-without-a-sentence-spells-its-ids
kind: issue
title: nested refusals whose inner type has no sentence spell ids as words through Display
status: open
opened: 2026-12-14
priority: P3
cost: M
---


## Finding

Found by `ux/inspector` (PR 9151, fix round 4), sweeping every refusal
that formats another inside its words (`{source}`, `{inner}`, `{0}`,
`{error}`, `{fault}`, `{e}`, `{refusal}`) for G4. Where the inner value
is a `Say` value the sweep composed it as a sentence (`Said(inner, by)`):
`EvalError` and its `DefinitionRefused`, `NodeErrorKind`'s Expr,
IndexCount, PoseScalar, MeasureNonFinite and PayloadExpr,
`SelectRefusal::BadValue`, `ObservedRefusal::Expr`, and in the viewer
`Refusal::ConstantRefused`, `PreviewError::Resolve`,
`SceneDocError::Edit`, `DocIoError::Persist` and
`VertexNameFault::Lookup`.

Fix round 5 widened the shape to **any refusal arm whose words format
an id-typed value** (`VarId`, `RecipeNodeId`, `StepId`, `SectionId`,
`MintId`, `ConstraintId`, an `Operand`), nested or not, found by removing
those types' `Display` impls from a scratch build of `editor-core` and
reading every site that no longer compiled. Each arm that can reach a
viewer surface now speaks through `Said` by its document:
`NodeErrorKind`'s UnresolvedRead, NoSuchPiece and PieceShape;
`EditError`'s OperandUnresolved, SourceRead, ProductRead,
NameStepNeverMinted and VarNameUnchanged; `ResolveError::ReadGone`,
`ResolveRefusal::ReadNotAnOutput`; `PoseFault`, `ProgramRefusal`,
`StepIdFault`, `SectionIdFault`, `coincide::Unwalked` and `Residual`,
`PinRefusal` and `pncad::trace::SketchTraceError`, each given a sentence
(`Say`) and composed by its enclosers; `SnapshotError`'s mint-log and
index-seat arms; `DivergedAt::Recorded`; and the split and inline doors'
dropped-step and dropped-section arms.

What is left cannot reach a viewer surface, or is not a refusal:

- `ProgramResolveFault`'s `Display` (`program.rs`, Unlisted and Members):
  an evaluation maps it to a `NodeErrorKind` before any sentence
  (`eval/mod.rs` `resolve_refusal`, Unlisted `unreachable!`), and only
  the kernel's own `trace.rs` returns it.
- `StepHandleRefusal` (`step_handle.rs`, Repeated, and its StepIds arm
  nesting `StepIdFault` by `Display`): the step-handle door has no viewer
  caller.
- `RemapError` (`refactor.rs`, three arms) and `Uncarried` (`refactor.rs`):
  the remap, split and inline doors have no viewer caller.
- `ConstraintId` in `EditError::UnknownConstraint` and
  `SnapshotError::ConstraintNotMinted` / `MateRefused`: a constraint's id
  is spelled `#<ordinal>`, which carries no digest, and a constraint its
  bundle does not hold has no numeral to say instead.
- `WorkspaceError` (carries `PersistError`, `DocumentId`), said through
  `Labelled`, which is `Speaker::TAG`: `session/refuse.rs`'s
  `Refusal::Io` History arm and `Refusal::Workspace`, `history.rs`,
  `app.rs`, `bin/viewer.rs`. It wants a sentence of its own; the
  viewer's `Speaker::TAG` census admits the two `refuse.rs` sites by this
  row.
- Not refusals: `Minted`'s and `VarRef`'s `Display`, `OperandSlot`'s
  labels (a constraint's ordinal), the witness report in `clearance.rs`,
  a formula's unparse (`expr.rs`, which the viewer says through
  `props::shown_formula`), and the `unreachable!` and `expect` messages
  in `edit.rs` and `eval/wire.rs`.
- A name's words for a loft section its loft no longer holds
  (`Speaker::section_numeral` in `spoken.rs`, read by `names/words.rs`):
  a name's spelling, not a refusal's, which spells the section's tag.

The painted-run check (`app::drive::tags_in_plain_view`) fails any
driven frame that paints one of these, so a test reaching one goes red
by name.
