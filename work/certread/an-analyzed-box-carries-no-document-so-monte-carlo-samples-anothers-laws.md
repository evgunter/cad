---
id: an-analyzed-box-carries-no-document-so-monte-carlo-samples-anothers-laws
kind: issue
title: AnalyzedBox names no document: monte_carlo and drive accept a box taken of a twin or of an earlier version and answer from its distributions
status: open
opened: 2026-12-25
priority: P3
cost: E
---


Found by inspection; not run.

`AnalyzedBox` (`crates/editor-core/src/analysis.rs:196`) holds axes, an order and spoken names, and nothing says which document it was taken of. `monte_carlo` (`crates/editor-core/src/mc.rs:452`) reads the laws off the box (`laws_of`), not off the document. A box with a variable the document does not hold is refused at the evaluation (`ParamBoxError::UnknownParam`), but the ids of a twin recipe and of an edited copy match, so nothing refuses these:

```python
box = analyzed_box(doc)          # width ~ Normal(0.1 mm)
# edit `width`'s distribution to Normal(1 mm)
monte_carlo(doc, box)            # samples sigma = 0.1 mm
```

The report then states yields of a law the document no longer declares, under a docstring that says "draws from its own distributions" (`pncad.pyi`, `monte_carlo`). `drive` (`crates/editor-core/src/drive.rs:1662`) takes the same pair and has the same gap.

The other doors that take a document and a thing derived from it refuse a mismatch: `run_checks` and `Doc.product` by `evaluation_of_another_document`, `admit_range` by comparing the documents.

A document id alone catches the twin, not the edit. Comparing the box's nominals and distributions with the document's catches both. A caller who hands in a box with narrowed offsets on purpose must still be admitted: the box is documented as the caller's explicit choice, so compare the laws and not the offsets.
