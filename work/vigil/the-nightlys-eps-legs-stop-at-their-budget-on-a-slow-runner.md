---
id: the-nightlys-eps-legs-stop-at-their-budget-on-a-slow-runner
kind: issue
title: The nightly's full-suite legs stop at their time budget on most nights, leaving up to a third of a row's tests unreported
status: closed
opened: 2026-12-23
priority: P1
cost: E
branch: vigil/nightly-1e-12
pr: 9865
closed: 2026-12-25
---

Split from `the-nightlys-1e-12-legs-lose-their-runner-mid-suite`, whose
table says how each leg of the 12-19 to 12-22 nightlies ended. These are
the legs that kept their runner and ran out of their 105 minutes.

## Measured

Tests a stopped leg did not report, and what those tests took at the same
eps on the other nights (at the default eps for the 1e-6 row):

| night | leg | not reported | their test time |
|---|---|---|---|
| 12-19 | 1e-6 | 8,420 of 24,389 | 3.1 h |
| 12-20 | 1e-6 | 9,624 of 24,671 | 3.9 h |
| 12-20 | 1e-12 2of5 | 1,514 of 4,897 | 1.0 h |
| 12-20 | 1e-12 3of5 | 851 of 4,913 | 1.3 h |
| 12-21 | 1e-12 1of5, 2of5, 5of5 | 5,084 of 14,851 | 5.4 h |
| 12-22 | 1e-12 1of5, 2of5, 5of5 | 6,131 of 15,003 | 7.4 h |

Two more legs had reported every test but the one or two still running
(1e-12 4of5 on 12-20, default 2of3 on 12-22). A leg gets through four hours
of test time an hour, 7.0 in its budget.

Three things add up to it:

- **The 1e-6 row is one leg and has over 10 hours of tests.** It stopped on
  both nights it kept its runner, before any of what follows.
- **Hosted runners differ by up to 1.7 times.** That is the ratio of the
  median time of one shard's 2 to 300 s tests between 12-19 and 12-20,
  before the kernel's own change below. Shard 1of5 took 103 minutes on the
  first and 79 on the second, with nearly the same tests.
- **The kernel got slower on 12-20.** GREEN's PR 9828 traces that to PR 9514
  and an earlier merge, and files the rows on EMBEDSMOOTH and SCALAR; the
  open PR 9707 takes most of PR 9514's part back. The 1e-12
  tests that summed to 21.5 h on 12-20 sum to 27.7 h, each at the slower of
  its next two nights.

## The fix

- `BUDGET_MIN` goes from 105 to 180, which holds the longest leg measured
  (about 10 hours of tests on 12-22, 150 minutes and its tail). A budget
  costs only the minutes a leg uses, so a leg on a fast runner costs what it
  did, and a sixth shard would cost the same test time, its own minutes of
  setup, and a second runner at once.
- The 1e-6 row runs as two shards, since one leg would need about 155 to
  175 minutes on 12-20's kernel and more on today's. The second leg's own
  cost is one to four minutes of setup.
- `scripts/nightly-attribution.py` knew a stopped leg by its having run 104
  minutes. It now reads the `SIGINT` nextest records on each test the
  budget ended. On the four nights every leg stopped at its budget holds
  such tests, one to four each, and no other leg holds any.

**Cost in runner time**: about 2 runner-hours more on a night like 12-20
and 4 on one like 12-22, where a whole nightly is 24 to 28. All of it is
tests that went unreported. The run can end up to 75 minutes later.

No test's own limit moves: the 30-minute end stands.

## What the next scheduled nights must read

`full suite coverage` reports 0 missing at 1E-06 and at 1E-12, and no leg
says "ran out of time". If a 1e-12 leg still stops at 180 minutes, look at
the EMBEDSMOOTH rows before adding a shard. Once they close, a leg should
be back under 105 minutes, and the budget can come down with it.

## Night 1 of 3: 2026-12-23 (run 51255719130)

No leg reached its budget. The suites took 87 to 135 minutes; six of the ten
ran past the old 105. The two 1e-6 shards took 104 and 95 minutes.

## Night 2 of 3: 2026-12-24 (run 51517239357)

No leg reached its budget: 47 to 104 minutes for the whole job, against 87 to
135 on night 1. A third such night, and the budget can come down.

## Night 3 of 3: 2026-12-25 (run 51731502766)

No leg reached its budget: 50 to 134 minutes for the whole job. `full suite
coverage` read the least-ε row as missing, by its artifacts' new name alone: its
legs' own totals are the whole listing. Closed. The
budget stays at 180, since the longest leg passed the old 105 again and a
budget costs only the minutes a leg uses.
