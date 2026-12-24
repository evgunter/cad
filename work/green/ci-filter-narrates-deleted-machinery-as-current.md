---
id: ci-filter-narrates-deleted-machinery-as-current
kind: issue
title: ci-filter.py narrates deleted machinery as current, and still computes outputs no job reads (RUN_PNCAD_PY)
status: open
opened: 2026-09-28
priority: P4
cost: M
---


Found by the 2026-09-28 tracker sweep of `work/ciw/`, `work/tcost/` and
`work/tint/` after the CI-latency cut (`work/ciw/latency-cut.md`). The
sweep deleted the tracker rows about sampling, the lane axis, shards,
the archive hand-off and the read reach; `scripts/ci-filter.py` still
describes all of them, much of it in the present tense, and an agent
reading it would take them for live machinery.

## What is stale

- The module docstring (`scripts/ci-filter.py:1-355`): TIER=closure is
  described as *"the DEPENDENT CLOSURE PLUS THE READ REACH"* (`:19-26`),
  although `decorate` states at `:1241` that there is no read reach; the
  CONFIGURATION COVERAGE section (`:122-305`) argues sampling, lanes,
  shards, job minutes, `--config`, and a `the configuration this run
  gates` step `ci.yml` no longer has; `:335-343` cites
  `docs/CI-MINUTES-2026-08.md` and says the nightly's `--gated-set` row
  bounds a skipped suite's latency, where `nightly.yml`'s `full-suite`
  runs everything with no filter.
- Outputs no workflow reads: `REACHED` (`:74`), `CONFIG_SOURCE`
  (`:102`, `:2470`), and `RUN_PNCAD_PY`
  (`run-pncad-py-is-computed-and-gates-nothing`, merged below).
- Modes no workflow invokes: `--gated-set` (`gated_set`, `:2080`) and
  `--config` (`:3723`). `ci.yml`'s `workflow_dispatch` input is `scope`
  (`changed` / `all`), which maps to `--base` or `--force-all`.
- Billed-minute prose at `:138`, `:457`, `:1465`.

## The work

Rewrite the header to what the script does today (tiers, the dependent
closure plus test-utils, SEEDS, the per-file gate, the oracle and
viewer signals), in the present tense, and delete the dead modes and
outputs with their selftest cases, per
`docs/prompts/implementer-discipline.md`'s rule on a mode no workflow
invokes. `--gated-check` stays: `scripts/gates/gated-suite-paths.sh`
calls it.

Moved from TCOST to GREEN on 2026-11-20, by `git mv`, when TCOST merged into GREEN: TCOST held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one GREEN carries.

## Merged from `run-pncad-py-is-computed-and-gates-nothing`

Disclosed by the C1/C2/C3 restoration (branch `tcost/c1-c3-restore`),
which is what made it true, and filed in the same PR rather than left as
a sentence in one.

### The state

`ci.yml`'s `python suite (wheel + guide + north-star)` job runs when
the diff seeds `pncad-py` itself (the filter job's direct-path
`python` flag, which reads `SEEDS`), and nightly unconditionally. So:

- `scripts/ci-filter.py` still computes `RUN_PNCAD_PY` in `decorate`,
  off `pncad_py_seeds`' `cargo metadata` derivation of the members a
  build of the wheel compiles, with its fail-closed arms and about ten
  `--selftest` cases and a whole fixture graph (`_PY_FIXTURE_PKGS`)
  behind it.
- **No job reads it.** `ci.yml`'s `filter` publishes no
  `run_pncad_py` output.

The restoration kept it deliberately and said so at the site: the value
is echoed with the seeds it came from, so the filter's log answers "did
this change reach the bindings" for someone triaging a python-suite red.
That is a real use and a thin one, and it is not what the machinery was
built for.

### Why it is not just left alone

The sibling case was decided the other way in the same PR.
`scripts/doc-gate.sh`'s `--pr`/`--scope` mode had no caller left once
the rustdoc gate went back to running whole, and it was DELETED — a mode
no workflow invokes is the shape `docs/prompts/implementer-discipline.md`
names as the floor defect, and every sentence of its prose had become a
statement about a job that no longer exists. `RUN_PNCAD_PY` is the same
shape with a smaller blast radius: it is not a mode, nothing can invoke
it by mistake, and its arms are exercised by the filter's own selftest
rather than rotting. That is why it survived the same diff, not an
argument that it should survive the next one.

### What to decide

Either give it a consumer or delete the axis — the key, the
`pncad_py_seeds` call in `decorate`, `_PY_FIXTURE_PKGS` and the selftest
cases that pin it. `pncad_py_seeds` itself stays either way: the
`--selftest` banner prints the wheel's member set, which is how a reader
checks what the wheel compiles.

**Do not delete it as dead weight without reading the selftest first.**
Those cases are the only executable statement in the tree of which
members a `maturin build` compiles and which edges it does not follow
(above the wheel, dev-only), and that fact outlives the axis that used
it.

Moved from TCOST to GREEN on 2026-11-20, by `git mv`, when TCOST merged into GREEN: TCOST held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one GREEN carries.
