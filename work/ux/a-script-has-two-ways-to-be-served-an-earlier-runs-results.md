---
id: a-script-has-two-ways-to-be-served-an-earlier-runs-results
kind: issue
title: A script through Python is served from a prior evaluation, where the viewer keeps its results
status: open
opened: 2026-12-25
priority: P3
---


Found by the review of PR 10917 (2026-12-25). A document's runs are served
what earlier ones made in two ways:

- **a store of kept results** (`KeptResults`, `evaluate_kept`,
  `crates/editor-core/src/eval/kept.rs`), which the viewer holds for its open
  document;
- **the evaluation before it**, handed in as `prior`
  (`crates/editor-core/src/eval/mod.rs`, `evaluate`), which a script through
  Python uses (`crates/pncad-py/src/py/value.rs`, `evaluate`).

Each says for itself what may be served and under what terms, so a change to
one has to be made to the other. The second also serves less: one state back,
and nothing of a run that was stopped before it.

**Repair shape.** A script holds the results of its document, as a session
does, and `prior` goes from the public door. Drives have a store of their
own, which stays (`crates/editor-core/README.md`, "Results that outlive a run").
