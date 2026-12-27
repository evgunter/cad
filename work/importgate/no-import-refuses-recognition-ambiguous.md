---
id: no-import-refuses-recognition-ambiguous
kind: issue
title: No import refuses RecognitionAmbiguous, and the variant and Python's promoted_kind still stand
status: open
opened: 2026-12-26
priority: P3
cost: E
---

Found by the review of PR 11743 (its MINOR 2).

## What

`StepImportError::RecognitionAmbiguous` (`crates/step-import/src/error.rs`)
said that a face with several bounds, none stated outer, could not import
without promoting its spline wall. Such a wall's own chart reads its bounds, so
nothing refuses with it, and nothing in the import constructs it any more.
Still standing on it:

- `step_import::StepImportError::RecognitionAmbiguous`, its message and doc;
- Python's `recognition_ambiguous` tag and the attribute
  `StepImportError.promoted_kind`, which is now always `None`
  (`crates/pncad-py/src/py/value.rs`, `src/tags.rs`, `src/py/mod.rs`,
  `pncad.pyi`, `tests/test_binding_census.py`), and the tests that mint it;
- the prelude's account of `PromotedKind` (`crates/pncad/src/prelude.rs`) and
  `the_import_surface_is_matchable_and_fillable_through_the_prelude`
  (`crates/pncad/tests/all.rs`). `PromotedKind` itself stays: the import's
  report says with it what a surface was promoted to.

## What would close it

The variant and the attribute gone. That takes a documented attribute out of the
Python API, so it is a unit of its own.
