---
id: the-importers-refusals-are-held-to-no-sentence-budget
kind: issue
title: The importer's refusals, forwarded by an import node, are held to no sentence budget
status: open
opened: 2026-12-26
priority: P4
cost: M
---

Filed by the import node (`work/export/a-document-cannot-hold-an-imported-body.md`).

`NodeErrorKind::Import` forwards `step_import::StepImportError` unaltered, so
the importer's prose is now what a user reads at a node. The census of
forwarded refusals (`crates/editor-core/tests/refusal_concision_chains.rs`)
lists it `Unwelded`: no roster of the importer's variants is rendered and
held to the sentence budget, as the kernel's other refusals are.

**The kernel's sentences say whose distance it is, and may be wrong.** A
coincidence read at a file's band is "the file's declared coincidence distance
ε_in" (`geom_core::FileCoincidence`, `crates/geom-core/src/predicate.rs`, and
`geom-brep`'s `certify.rs`), also where the person wrote the distance and the
file declares another. `step-import`'s own sentences say "its".

## What closing it takes

A roster of `StepImportError`'s variants, exhaustive by a `match`, in
`step-import`'s own tests, held to the budget that
`refusal_concision_chains.rs` uses. Then the arm there names the file.
