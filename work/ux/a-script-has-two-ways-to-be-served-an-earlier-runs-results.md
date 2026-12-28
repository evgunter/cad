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

## Read 2026-12-26 (nothing run)

Does a Python script get nothing of a stopped run? No, that sentence above looks wrong. `evaluate`
(`crates/pncad-py/src/py/value.rs`) takes a prior whose run stopped (`p.ran` is `Err(run)`) and hands
that run on as the `PriorRun`, and `test_a_canceled_run_is_a_legal_prior`
(`crates/pncad-py/tests/test_cancellation.py`) says that such a prior reuses whatever it finished.
What stands is "one state back": one evaluation is handed in, and nothing older than it holds.
What the repair touches: `prior=` is a public keyword, in `crates/pncad-py/pncad.pyi` and used by
`test_binding_census.py`, `test_assembly_eval.py`, `test_work_factor.py`, `test_cancellation.py`
and the `ty_fixtures`; and `Evaluation.reused` is documented by it. No file of `crates/pncad-py`
names `KeptResults`.
