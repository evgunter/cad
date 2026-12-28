---
id: libtest-filtered-ci-steps-pass-when-the-filter-matches-nothing
kind: issue
title: CI steps that select tests by a libtest name filter pass when the filter matches nothing
status: open
opened: 2026-12-25
priority: P3
cost: C
---

`cargo test -- <name filter>` exits 0 when the filter matches no test, so a
renamed module turns these steps into green runs over nothing:

- .github/workflows/nightly.yml:834, `topo-scalpel`: `-- surgery::tests::`. This is the only
  run of `topo/per-op-postcondition`: the `all-features` job holds that
  feature out;
- .github/workflows/nightly.yml:561, the demo sweep's bracketed bodies: `k_probe_brackets`;
- .github/workflows/ci.yml:897, `topo-release`, three filters in one run (and
  its copy in `nightly.yml`). Its floor,
  `grep -qE '^test result: ok\. [1-9][0-9]* passed'`, holds the sum, so two of
  the three can match nothing.

All of these match today (read on 2026-12-25 by the names in the sources, not
by a run). `scripts/k_probe_sweep.sh`'s `finish_run` is the same guard done
per selection.

The fix: `cargo nextest run`, which refuses an empty selection, one call per
filter; or the `test result:` floor after each filter.
Beside it: `work/vigil/an-extra-eps-step-that-selects-no-test-reads-green.md`
is the per-PR eps step, which passes `--no-tests=warn` on purpose.
