---
id: main-red-blend-junction-verdict-executes-four-tests-under-its-floor-of-five
kind: issue
title: Main red (nightly k-lint dev-probe): sweep's blend_junction_verdict executes 4 tests under the plain selection, below its floor of 5
status: closed
opened: 2026-12-18
closed: 2027-01-02
priority: P2
cost: E
---


Found by the GREEN orchestrator reading nightly run 50231795263 (main 3482a6daae, 2026-12-18), job `k-lint (dev-probe)` (154923965569):

```
probe-suite-census: sweep's `blend_junction_verdict` was SELECTED under the `plain` selection and executed 4 test(s), below the 5 its execution was argued for.
```

The floor is `plain:sweep:blend_junction_verdict:5` at `scripts/gates/probe-suite-census.sh:217`. Either a test left the module (re-bless the floor at 4, naming the merge that moved it) or one stopped being selected (find why). The 12-17 nightly's same job was red too; whether on this census has not been read.

## The floor was one above the file (2027-01-02, GREEN lane A)

No test left the module, and none stopped being selected. The floor
`plain:sweep:blend_junction_verdict:5` was written on 2026-12-02 (strut, commit
`9cf727c0edc`), the same day the file's fourth test came in (`f838b2f0e2d`, predicate
four's no-band reading, `probe`-gated), and the file has held four `#[test]`s from then to
main `1f0510fcfa2`. The nightly's `k-lint (dev-probe)` job read four executed in each run
read: 12-12, 12-15, 12-16, 12-17 and Jan 2. The floor is four now, with that reason
beside it in `scripts/gates/probe-suite-census.sh`.

