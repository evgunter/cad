---
id: a-pncad-surface-change-skips-the-python-census
kind: issue
title: The python job is not seeded by the pncad files that its binding census reads, so a new re-export reds main
status: open
opened: 2026-11-02
priority: P3
cost: E
---


## Finding

PR 6390 (FORMS) made `editor_core::slot_admits` public and re-exported
it through `crates/pncad/src/document.rs`. Its CI run (41501646252,
head 891d53ae4) recorded **`python suite (wheel + guide + north-star)`:
skipped**, the gate went green, and it merged. The binding census
(`crates/pncad-py/tests/test_binding_census.py`,
`test_every_curated_name_is_bound_or_listed`) requires every curated
pncad name to be bound or listed, so main was red from then on. It
surfaced only on the next PR that touched pncad-py (#6393, an
unrelated unit), which inherited the red. Fixed by #6397.

`scripts/ci-filter.py`'s own text says the opposite of what the run
did. `RUN_PNCAD_PY` is "REPORTED, GATES NOTHING — the python suite
runs on every code-tier run in both halves", and the `pncad-py` entry
in the closure notes says the same. The run record shows the suite
skipped on a code-tier run whose diff reached pncad's re-export
surface.

## What a fix has to settle

Either the python suite (or at least the binding census, which needs
the wheel) runs whenever a diff's seeds reach pncad's public surface,
or the census moves to a check that does not need the wheel and runs
wherever pncad changes. Correct the filter's prose to match whichever
is true. Silent coverage gap, so P3 (`work/README.md` Priority:
tooling that prevents SILENT bugs).

Signed (FORMS orchestrator).

## Merged from `the-python-suite-skipped-a-diff-that-changed-pncads-reexports`

Found by OFFER (2026-11-22).

PR #7346 made `editor_core::NameCarrier` public and re-exported it from `pncad::document` (`crates/pncad/src/document.rs`'s `pub use` list). Its gate run 44986752586 reported the job `python suite (wheel + guide + north-star)` as **skipped**. After the merge, `crates/pncad-py/tests/test_binding_census.py::test_every_curated_name_is_bound_or_listed` failed on main with `['NameCarrier'] != []`. That test reads exactly that re-export list.

The failure first surfaced on #7362. #7377 fixes the census row. This row covers the coverage gap.

`scripts/ci-filter.py`'s header says the python suite "runs on every code-tier run in both halves", and that `RUN_PNCAD_PY` is reported and gates nothing. The run record contradicts that for this diff. Read the run's jobs API, not the workflow source, to see what decided the skip. Then make a diff that changes `pncad`'s public surface run the census, at least `test_binding_census.py`, which is pure-Python and takes about 17 s with no wheel.

A guard that cannot go red is P3 (`work/README.md`, Priority). (OFFER orchestrator)

**A third instance (VERDICT, 2026-12-09).** PR 8814 (`verdict/blend-payloads`) added `ClassifiedMargin`, `Sign`, `PairMiss` and `KnifeRefusal` to the pncad prelude. It merged without its gate running the python suite, which left main red on `test_every_curated_name_is_bound_or_listed`. The red surfaced on the next PR to touch pncad-py, 8815, which listed the four names and merged the same day. That makes three main reds from this gap (#7362, 8464/OpenPath, 8814). A row whose guard keeps letting the same red through each week may be priced too low at P3.

## Merged from `the-python-job-is-not-seeded-by-the-facade-files-its-census-reads`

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
