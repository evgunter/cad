---
id: vigil
kind: program
title: VIGIL — hosted CI's running, the gates' matchers and harness, and the tests that pass without checking
status: active
opened: 2026-12-22
group: infra/ci
prefix: vigil/
tag: (VIGIL orchestrator)
paths: [.github/workflows/*, local-scripts/*, scripts/check-*.py, scripts/check_admesh.sh, scripts/check_step.sh, scripts/tess_budget_sweep.sh, scripts/gates/*, crates/*/tests/*, crates/test-utils/*]
keep_out: [opened 2026-12-22 by cutting CIW along the census redesign - every census or count table being turned into a type or a site marker and every row on the readers and bounds that work rewrites stay on CIW (work/ciw/program.md) and its lanes are live, test_utils::source and the recourse rosters are being deleted by CIW's decided-names lane, Bounds::lo and hi are being replaced under CERTREAD's row by PR 9769's lanes so a test edited here may need a merge of main, scripts/ci-filter.py is S-TCOST's, scripts/work.py changes only with work/README.md, tools/* is INSTR's, what a main push re-gates is an [ev] ruling]
---

**What watches the tree, and whether it is awake.** Three kinds of row,
one question: *what goes red if this stops being true?*

- **Hosted CI's running**: runners, queues, the nightly's lost legs,
  which tests a diff selects, and whose merge a red belongs to.
- **Gates that cannot see what they claim**: a matcher that misses a
  spelling, and the harness every gate runs on (`scripts/gates/lib.sh`).
- **Tests that pass without checking**: a floor nothing can trip, a
  bound that widens with the error, a fixture nobody asserts, a helper
  copied until the copies disagree.

The census redesign (PR 8965's rule, and the types and markers that carry
it out) is CIW's. Charter and order: `work/vigil/plan.md`; narrative in
`work/vigil/log.md`.
