---
id: four-ci-script-selftests-run-in-no-job
kind: issue
title: The self-tests of work.py, ci-pin, check-python-lint, apt-install and tess_budget_cut run in no job
status: open
opened: 2026-12-25
priority: P3
cost: C
---

Five scripts that CI relies on carry a `--selftest` that no workflow, gate
or script calls (`git grep -- --selftest .github scripts`):

- `scripts/work.py`, whose `lint` is the first step of `ci.yml`'s `lint` job and
  the only `work.py` command there; its self-test is about 480 lines;
- `scripts/ci-pin.py`, the one reader of `ci.yml`'s tool pins;
- `scripts/check-python-lint.py`. Its `check_marker` docstring says "both
  hosted invocations (`--selftest` and the real run) carry it", but
  `ci.yml` (.github/workflows/ci.yml:341) has only the real run;
- `scripts/apt-install.sh`;
- `scripts/tess_budget_cut.sh`, whose stamp grammar `tools/tess-lint` reads.

So an edit that breaks a case these tables hold is seen by nobody until
someone runs the self-test by hand. The other scripts' self-tests run in
`ci.yml`'s `lint` job or in the nightly's `gate-selftests` job (.github/workflows/nightly.yml:225),
and the clippy censuses' run from their gates.

Read on 2026-12-25: all five pass locally, `check-python-lint.py` with only
its pin cases, since the box's ruff was not the pinned version.

The fix: one step each in the nightly's `gate-selftests` job. The python-lint
one needs the pinned ruff and `REQUIRE_RUFF: "1"`, so it belongs beside the
real run in `lint`, where both are set.
