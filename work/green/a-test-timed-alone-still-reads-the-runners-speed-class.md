---
id: a-test-timed-alone-still-reads-the-runners-speed-class
kind: issue
title: A test timed alone still reads the runner's speed class: two drift runs named 134 and 242 tests
status: closed
opened: 2026-11-22
priority: P1
cost: M
design: true
refs: [7448, 7397]
closed: 2026-12-03
pr: 7739
---


Filed by the GREEN `green/fast-set-bar` lane (U11, PR 7448), 2026-11-22.

## What was measured

PR 7448 has the drift check (`scripts/fast-set-drift.py`) re-time fast-set tests alone, three times each, with the fastest kept, on main's build. Two dispatches of it ran on the same two PR runs' readings:
- run 45084526868 named 134 tests (65 app, 69 kernel);
- run 45093266519 named 242 tests (30 app, 212 kernel).

The screen differed between the two runs (a median of 0.324 s against 0.25 s), but that does not explain the gap. On the tests both runs timed, the second run's alone readings were **0.768×** the first's on the app shard (68 tests) and **1.323×** on the kernel shard (236 tests). These are the runner speed classes U10 found (about 0.8, 1.0 and 1.33), and timing alone does not remove them. 95 tests were over 0.25 s alone in both runs, and 281 were over in at least one.

## What it costs

Both readers of the 0.25 s bar take one runner's reading:
- **The gate** (`check-fast-set-times.py`) reads the PR's own runner. A test that costs 0.2 s on a 1.0 runner reads about 0.26 s on the slow class. Designer B accepted that flap in PR 7397, as a small one on the author's side.
- **The drift check** reads its own runner, so its list swings with that runner's class. On the slow class the list includes cheap tests, and moving those cuts the fast set for nothing. On the fast class it misses tests.

## What is not decided

- Take the drift list only from tests that are over the bar on more than one day's run.
- Normalise each run's readings by a reference workload timed on the same runner.
- Take the bar on the median runner class: drop or rescale a run whose reference reads a slow or fast class.

Choosing among these changes how the ratified rule is measured, so it is a design question for GREEN (and Ev, if it changes the rule's text).

## Who reads the drift

GREEN's orchestrator reads the latest run of `.github/workflows/fast-set-drift.yml` at the start of each sitting, since a scheduled red notifies only by email. Nothing in `memories/` or `docs/prompts/` says so yet: writing it there is Ev's call (PR 7448's review, finding 8).

## 2026-11-24: two designers agree; asked of Ev

Two Opus designers weighed this independently. Their reports are at
`~/.local/share/cad-work/green-speedclass-designer-{a,b}.md`, and both
reach the same recommendation.
- **The speed class is one multiplier per runner, not noise.** One test
  timed three times alone on one runner agrees to within about 1–2%. The
  two drift runs differ by one factor over the whole population: 0.77× on
  app and 1.32× on kernel, with deciles of 0.75–0.81 and 1.26–1.49.
- **Dividing that factor out makes the lists agree.** The app lists then
  agree on 68/68 and the kernel lists on 223/238, and the 15 left over sit
  near the bar.
- **The recommendation:** time a fixed, dependency-free reference
  workload in each re-time pass, and scale every alone reading to the
  median hosted runner. One definition, in `scripts/fast_set_alone.py`,
  serves the gate and the drift check alike. Both screens widen to the
  bar × 0.75.
- **What it costs:** about 0.25 s per re-time pass, and only on jobs
  that re-time anything.
- **Rejected:**
  - persistence across days, which filters noise and cannot remove a
    bias;
  - dropping off-class runs, which leaves no drift reading on most days;
  - a table from CPU model to speed class.

The gate half rewords ratified text (`implementer-discipline.md` §2) and
reverses PR 7397's acceptance of the gate-side flap, so it is asked of Ev
in an `[ev]` PR.

**Until Ev rules,** the orchestrator moves only tests the drift names at
0.33 s or more raw. A test that reads that raw costs at least 0.25 s on
any runner class.

**A reading from ONEROUND (2026-12-01), for whoever takes this row.** `docs/prompts/implementer-discipline.md` §2 says a fast-set test's cost is "scaled to the median hosted runner by a reference workload timed beside it" (PR 7705). A lane timing tests against the bar on main `ba4085464` found no such scaling in `scripts/check-fast-set-times.py` or `scripts/fast_set_alone.py`: both take the fastest of three alone readings on the gate's own runner, unscaled; and a grep of `scripts/`, `.github/` and `.config/` for "reference workload" and "median hosted" finds nothing. Either the scaling lives somewhere that grep does not reach, or the sentence describes what is not built. Not looked into further. The same lane's anchor between its box and one hosted run was 0.613 (hosted 1.082 s against 1.765 s), and the two hosted readings of one test it had were 1.082 s and 1.329 s, the speed classes this row measures.

## Closed (2026-12-03)

PR 7739 built the designers' recommendation as PR 7705 approved it:
- a dependency-free reference workload, `crates/speed-reference`;
- `scripts/fast_set_alone.py` times it in every re-time pass and scales each alone reading to the median runner class (EPYC 9V74, nominal 0.20 s);
- the gate and the drift check both read the scaled cost, screen from the bar × 0.75, and fail loud on a runner factor under 0.75.

This answers ONEROUND's 2026-12-01 reading above: `implementer-discipline.md` §2's "scaled to the median hosted runner" is now built.

**Calibration** came from drift dispatches 45544415215, 45544419536 and 45544423730 (first round), then 47047380696 and 47050449551 (second round, on the head merged with main a week later). A runner's three reference readings agree to within 1%.

The residual is |test ratio ÷ reference ratio − 1| per test, over the same-shard pairs on the same code:

| pair | tests | tests' median ratio | reference ratio | residual median / p90 |
|---|---|---|---|---|
| app: 7763 → 9V74 | 196 | 0.800 | 0.816 | 2.7% / 6.5% |
| app: 7763 → 7763 | 196 | 0.982 | 1.000 | 2.0% / 5.3% |
| app: 9V74 → 7763 | 196 | 1.226 | 1.225 | 2.3% / 5.5% |
| kernel: 8573C → 6975P-C | 591 | 0.776 | 0.781 | 2.0% / 5.8% |
| kernel: 9V45 → 8573C | 592 | 1.500 | 1.352 | 11.2% / 16.9% |
| kernel: 9V45 → 6975P-C | 589 | 1.157 | 1.057 | 9.7% / 15.4% |
| app: 9V74 → 6975P-C (second round) | 165 | 0.842 | 0.840 | 3.7% / 9.8% |
| kernel: 8573C → 7763 (second round) | 474 | 1.303 | 1.310 | 3.3% / 13.4% |

Pairs that span the two rounds are left out: they carry main's week of code change, +7% to +22% on both shards.

**EPYC 9V45 (Zen 5)** is the one model the reference tracks poorly. On it, the kernel tests run about 10% faster than the reference implies: its factor reads 0.795 where the tests imply about 0.73. A cost there therefore reads about 9% low, and the 0.75 floor is marginal.

The orchestrator's decision (2026-12-03) was to ship it as is. Everywhere else it removes a 25–30% bias, and on 9V45 it shrinks the bias to about 9%. If a 9V45 reading ever flips a gate or drift verdict, the fallback is a panel of real fast-set tests as the reference, which tracks by construction.

**Gate cost:** at most about 0.75 s for the reference (0.25 s × 3 passes), plus one compile of a dependency-free crate on a scoped PR. Nothing is added when nothing is re-timed.
