---
id: a-nested-refusal-without-a-sentence-spells-its-ids
kind: issue
title: nested refusals whose inner type has no sentence spell ids as words through Display
status: open
opened: 2026-12-14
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

What is left nests a type with **no sentence**, whose `Display` writes an
id as words. Each wants a `Say` impl (its ids as mentions or `ByTag`
runs, its kernel text unchanged) and its encloser composing it through
`Said`:

- `StepIdFault` (`step: StepId`): `edit.rs:4459`,
  `persist/check.rs:1751`, `program.rs:1513`, `step_handle.rs:375`.
- `SectionIdFault` (`section: SectionId`): `edit.rs:4467`.
- `PoseFault` (`var: VarId`): `edit.rs:4488`, `persist/check.rs:1868`.
- `ProgramRefusal` (VarId in `Unlisted`, `NotAnIndex`,
  `StrayIndexRead`; `StepIds`): `edit.rs:4356`, `persist/mod.rs:501`.
- `ProgramResolveFault::Expr` (`program.rs:2701`): nests `EvalError`
  through `Display`; the type itself has no sentence.
- `coincide::Unwalked` (RecipeNodeId, VarId): `coincide.rs:549,552,584`.
- `WorkspaceError` (carries `PersistError`, `DocumentId`):
  `docio.rs:162`, `history.rs:97,113`, `app.rs:926,3987`,
  `bin/viewer.rs:68`.
- `SketchTraceError` (`Lower(EditError)`, `Read(NodeErrorKind)`):
  `session.rs:7475`, read by `pane/create.rs:2229`.
- `scene::PinRefusal` (`node: RecipeNodeId` printed raw):
  `scene.rs:924`.

The painted-run check (`app::drive::tags_in_plain_view`) fails any
driven frame that paints one of these, so a test reaching one goes red
by name.
