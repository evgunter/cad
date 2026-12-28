---
id: probe-sweep-frequency-claims-outlive-the-move-to-nightly
kind: issue
title: the probe census's --citations mode looks for its step in ci.yml, and five Rust headers say every code-tier run has the k-lint rows; both moved to nightly
status: open
opened: 2026-12-26
priority: P4
cost: E
---

`49d5b2aee` (2026-09-28) moved the `k-lint` job from
`.github/workflows/ci.yml` to `nightly.yml`. Found while correcting the
same claim in `docs/K-REPORT.md`
(`work/instr/k-report-still-names-ci-yml-for-the-k-lint-row.md`).

**The census.** `bash scripts/gates/probe-suite-census.sh --citations`
fails on main, with two errors. It looks in `ci.yml` for the step
`compile and list every probe-gated test target`, which `nightly.yml`
now carries, and it reports `nightly.yml` as an undeclared citation. No
CI job runs this mode (the comment on `CITED_STEP` says so), so nothing
is red. The fix points `CITED_STEP`'s check, `CITATION_EXEMPT` and the
selftest fixture at `nightly.yml`.

**The headers.** Each says that the rows run on every code-tier run, or
on every building merge:

- `crates/sweep/tests/k_report.rs`, "CI both type-checks and runs this
  harness on every building merge" and the paragraph after it;
- `crates/geom-core/tests/certified_door.rs`, "Every row here executes
  on CI", which also says 1 run in 5 in the same paragraph;
- `crates/topo/tests/probe_s5_sectors.rs`, "a drift in either reds the
  merge";
- `crates/mesh/tests/probe_review.rs`, the FREQUENCY paragraph. `ci.yml`
  does still run this suite, in its `mesh --features budget` step;
- `tools/tess-meter/src/lib.rs`, "Those rows are UNCONDITIONAL since
  2026-09-04". `ci.yml`'s `tools` job still runs the crate's own tests,
  and the budget sweep and its lint are nightly.

`scripts/ci-filter.py`'s comment above `KLINT_ROWS` ("Both are
unconditional again") and the job names in the census's cost table are
the same.

Search used: `grep -rn "code-tier run\|every building" crates tools
demos scripts`. It cannot match a claim worded another way.
