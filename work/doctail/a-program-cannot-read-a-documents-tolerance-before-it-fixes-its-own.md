---
id: a-program-cannot-read-a-documents-tolerance-before-it-fixes-its-own
kind: issue
title: A program cannot read a document's tolerance before it has fixed its own
status: open
opened: 2026-12-26
priority: P3
cost: E
---


`Tolerance::init_document_eps` (`crates/geom-core/src/tolerance.rs`) lets
a run take its ε from a document, ahead of the environment's. A program
has no way to use it on a saved one. `persist::load`
(`crates/editor-core/src/persist/mod.rs`) takes a `Tol`, so whoever loads
has already committed the run's ε, and no door reads the recorded ε out
of a file without loading it.

What follows:

- a document saved at another ε than the run's refuses as
  `PersistError::ToleranceConflict`, and the caller's one recourse is to
  start again with `CAD_TOLERANCE_EPS` set to what the refusal names;
- under an environment that the kernel refuses, a program is refused
  before it reads the document's ε, which could have been the run's;
- in `reconcile_epsilon` (same file) the call of `init_document_eps`
  never commits: it answers `AlreadyInitialized` each time.

A door that reads the recorded ε from the text, for a program to pass to
`init_document_eps` before its first `Tol`, would make the stated order
usable. If nothing should run at a document's ε, `init_document_eps` has
no caller in a program and goes instead.
