---
id: a-pr-gate-runs-twenty-minutes-before-any-queue
kind: issue
title: A PR's gate takes twenty minutes of running time with no queue at all, so the latency alarm cannot be reliably green
opened: 2026-12-23
status: review
priority: P0
cost: H
branch: vigil/gate-long-pole
pr: 9964
---

The nightly's `PR CI latency (alarm)` reads the median wall-clock of a day's
pull-request runs of `ci.yml`, queue included, against 20 minutes. This row is
the half that is not queue. It is P0 because the alarm's own number is
(`work/README.md`): with every runner free, the median run still took longer
than the alarm allows.

## Measured (Actions jobs API)

1,503 pull-request runs created 2026-12-19 to 12-23 04:20Z; the 556 that ended
in success or failure are the ones the alarm counts. Running time is `change
filter`, plus the longest job, plus `gate ok`, with no wait for a runner.

**Median 20.7 minutes, p75 28.0. 76% of runs are over the 15-minute bar.** By
day: 23.9, 20.9, 19.9, 20.3. The 443 runs that test anything: 22.1.

| job | longest in | ran in | median / p90 (min) | median run if it were cut to the next longest | share of runner minutes |
|---|---|---|---|---|---|
| `lint` | 169 | 524 | 13.6 / 18.9 | 19.7 | 14% |
| `test (kernel)` | 147 | 429 | 17.4 / 25.2 | 19.1 | 18% |
| `slow set` | 122 | 433 | 14.4 / 40.6 | 19.6 | 20% |
| tour walk at 1e-12 | 31 | 66 | 30.5 / 41.6 | 20.6 | 5% |
| `sym instrument` | 25 | 83 | 22.1 / 45.6 | 20.4 | 5% |
| `corrupt input` | 10 | 352 | 12.7 / 15.7 | 20.7 | 10% |
| `test (app)` | 9 | 193 | 14.6 / 20.9 | 20.7 | 7% |
| demos, viewer, mesh budget | 9 | | | 20.7 | 14% |
| `change filter` | every run waits for it | 558 | 1.7 / 2.1 | 18.9 without it | 3% |

(The minutes count cancelled runs too: 59,500 in all.) No one job is the pole:
three trade places, and none of them alone brings the median far under 20.

Where those jobs' time goes, median minutes of a step: `test (kernel)` builds
for 12.4 and runs tests for 1.9 and 2.4 (default and extra ε); `slow set`
builds for 11.3 and tests for 1.2; `lint`, on a diff with code, is clippy 6.6,
rustdoc 4.2, gates 3.2, rustfmt 0.7. Checkout, toolchain, cache and nextest are
0.7 together. `change filter` is a full clone, 1.2, and the classification, 0.5.

## What was done twice

1. **The full clone.** `change filter` fetched every file of every commit to
   read a few commits' files. It fetches the commits alone now (`filter:
   tree:0`) and git gets the rest when a command reads it. From one machine the
   fetch and checkout go from 80 seconds to 19 (the hosted step takes 70); the
   classification gives the same answer in both clones.
2. **The classification** lexed all 3,900 Rust files, one character at a time
   and twice each, to find the few that compile in a Markdown page. It lexes
   only files that spell an include macro, and copies the text between two
   quotes or comments whole. 35 seconds to 7 locally. The view is byte for byte
   the old one on every file in the tree and on 600,000 random fragments, and
   the output is the same for ten merged diffs.

   1 and 2 on a hosted runner (PR 9964's draft run 51275472923): checkout 16
   seconds, classification 12, against medians of 70 and 30.
3. **clippy** checked the scope four times, once for each of four argument
   lists. The gating pass repeated every test target only to say what the
   forced pass had said; one library pass differed from the first in its
   arguments alone, and is a replay of cargo's cache now; the two that are left
   are one chain of crates each, and run side by side. 500 seconds to 257
   locally for a topo diff's scope.
4. **rustdoc** checked the workspace twice, and the viewer's graph twice again,
   because examples turn on dev-dependencies. Examples go with the libraries.
   363 seconds to 217 locally.
5. **rustfmt** formatted the tree on one core. 30 seconds to 11.
6. **topo's library, before topo's unit tests.** Each crate names itself as a
   dev-dependency to turn its testing features on, so cargo held the unit-test
   harness (topo's is the longest unit of the build, eight minutes) until the
   library had finished, though the harness uses nothing of it. The gate's
   builds have the pin crates for those features, so they drop the edge
   (`scripts/cut-self-dev-deps.py`, which runs `check-gate-features.py` on the
   committed manifests, then cuts, and is red if a resolved feature moved).
7. **Line tables**, generated for every test build and stripped by the linker
   from every binary, so no backtrace showed a line before and none does now.
   `sym instrument` alone kept them: it was not stripped, and its backtraces
   lose their line numbers. A failed assertion still prints its own.
8. **Third-party crates**, compiled again in every build job for over a
   week because the job that saves them never finishes:
   `main-push-ci-dies-priming-the-build-cache-on-every-run-today`.
9. **`sym instrument`** built all of editor-core's tests from nothing, on a
   cache key no run of main ever saved, with the link-time pass the test job
   turned off. It takes the test job's build and one test target.

6 and 7 together, on hosted runners, each pair on one machine and in both
orders (run 51265574944, `-p geom-brep -p sweep -p topo`, dependencies warm):

| | before | after |
|---|---|---|
| Xeon 6975P-C | 813 s | 685 s |
| second runner, the other order | 1,033 s | 883 s |

The same 12,115 tests ran and passed each time. Free memory at its lowest went
from 585 MB with 2.2 GB of swap in use to 2,154 MB on the first, and from 4.6
to 2.3 GB on the second. For the slow set's most common build (`-p topo --lib`)
6 alone is 668 to 542 seconds locally. `sym instrument` builds in 749 seconds
there with its dependencies warm, against 1,070 to 1,510 in seven recent jobs
that had none.

## What it should come to

The 556 runs again with those steps shortened by the ratios above:

| | median | p75 | over 15 min | runner minutes |
|---|---|---|---|---|
| today | 20.7 | 28.0 | 76% | |
| 1 and 2 | 19.4 | 26.8 | 72% | -2% |
| 3 to 5 | 19.7 | 28.0 | 70% | -5% |
| 6 to 8 | 19.4 | 24.8 | 74% | -7% |
| all nine | **16.3** | 23.4 | 58% | **-15%** |

That is a projection: local ratios carried to hosted steps, and it assumes the
priming job saves its cache once this is on main. It counts no queue.

## Next levers

- `the-slow-set-job-builds-eleven-minutes-to-run-one-minute-of-tests`: no
  minutes off the median, 5% off the runners'.
- `the-corrupt-input-job-builds-topo-twice-at-release-to-run-a-few-tests`: half
  a minute, and 4%.
- `the-lint-jobs-gates-step-is-back-at-three-minutes`: nothing off the median
  after this, 2.6% of minutes, and most of a prose-only pull request's wait.
- `closure.yml` builds the same scopes and keeps the self edge: it holds its
  build to two jobs for memory, so the earlier harness would have to be
  measured there first.
- `work/topo/topos-unit-tests-recompile-the-whole-crate-on-every-topo-closure-pr`:
  topo's unit-test harness is still the last unit of the build in both runs.

## Done when

A scheduled nightly after the merge prints a median under 20 on a day whose
queue is short, and the running-time median read the same way is near the
projection. The 15-minute bar is not met by this.
