---
id: main-red-the-binding-census-does-not-list-openpath
kind: issue
title: main red: the binding census finds pncad's OpenPath re-export neither bound nor listed
status: closed
closed: 2026-12-06
pr: 8503
opened: 2026-12-06
priority: P1
cost: E
---



## Finding

Reported by HELDRECORDS's census-rows lane on PR 8490 at 683d1e285f,
after a merge of main. The python suite's
`crates/pncad-py/tests/test_binding_census.py`
`TestBindingCensus.test_every_curated_name_is_bound_or_listed` fails
with `['OpenPath'] != []`. Not rerun here.

The cause: PR 8464 (`pydoor/open-chain`, merged as `e81993c569`)
re-exports `OpenPath` from the prelude, at
`crates/pncad/src/prelude.rs:210` and `crates/pncad/src/profile.rs:94`.
No Python binding takes it (`pncad.pyi` has `ClosedLoop` but no
`OpenPath`), and the census's lists don't name it either. None of PR
8464's last heads ran the python suite; it was skipped or cancelled.
Main's own CI skips the suite too, so main reads green while every
python-touching PR inherits the red. That is the class
`work/green/the-python-suite-skipped-a-diff-that-changed-pncads-reexports.md`
names, and the precedent is `main-red-the-binding-census-misses-evaluation-parts-sym` (PR 8182).

PR 8548 (`pydoor/doc-path`, open at the time of writing) edits the
census but does not list `OpenPath`.

**Done when** `OpenPath` is bound, or listed in the census with a
reason: `SHAPE` beside `PartialPath`, or a `GAP` naming its owner if
Python should get a path door. Which of the two is PYDOOR's call. The
python suite must be green on the PR that does it.

## Closed (2026-12-06)

PYDOOR's PR 8503 (`pydoor/seat`, commit `a3f23af4f2b`) lists `OpenPath`
in the census, and the census-rows lane saw the python suite green on
PR 8490 after merging it.
