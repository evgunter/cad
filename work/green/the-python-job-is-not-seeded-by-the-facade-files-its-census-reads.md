---
id: the-python-job-is-not-seeded-by-the-facade-files-its-census-reads
kind: issue
title: The python job is not seeded by an edit to the pncad facade files the binding census reads as text, and ci-filter's comment says the suite runs on every code-tier run
status: closed
opened: 2026-12-13
closed: 2026-12-24
---


Found by the review of PR 9198 (2026-12-13). That PR re-exported two
names from `crates/pncad/src/analysis.rs`, and its hosted run skipped
the python job. On that head,
`crates/pncad-py/tests/test_binding_census.py::test_every_curated_name_is_bound_or_listed`
failed with `['PartedAt', 'Parting']`. The census reads the facade
files as text (`FACADE_FILES`: `document.rs`, `select.rs`, `prelude.rs`,
`analysis.rs` under `crates/pncad/src/`), but `ci.yml`'s filter step
sets `flag python "seeded pncad-py"`. An edit to `pncad`'s sources does
not seed `pncad-py` there, so no PR run tests the census against it.

**A false comment.** `scripts/ci-filter.py`'s `RUN_PNCAD_PY` help line
("REPORTED, GATES NOTHING — the python suite runs on every code-tier
run in both halves") and its block comment near "NO JOB READS IT"
describe a job that runs on every code-tier run. `ci.yml` gates the
python job on `run_python` (`if: needs.filter.outputs.run_python == 'true'`).

**Other python tests under `crates/` that open Rust sources as text**
(grep for `.rs"` paths opened from `crates/*/tests/*.py`):
- `test_binding_census.py`: the facade files, plus
  `crates/topo/src/props/settle.rs`;
- `test_assembly_eval.py`: `demos/tour/src/assembly.rs`.

An edit to either of those files leaves the python job unseeded in the
same way. Other python tests name `.rs` files in prose only.

What it wants: seed the python job from the files the suite reads as
text, the reader-shaped rule ci-filter already holds for markdown
(`_markdown_python_readers`). Then make the comment say what the job
does. (BOXFINISH parted-at lane)

## Closed (2026-12-24, tracker clean-up): merged into `a-pncad-surface-change-skips-the-python-census`

The same work: one lane would do both in one change. Its text is carried there.
