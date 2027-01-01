# Daily speed-up: measurements and log

Ev's standing job (2026-12-22): each day, find and speed up one thing in the
kernel or in CI, one to three fixes a day, more only for a new regression or
something egregious. This branch is where every session of that job reads the
old measurements and adds its own. It is an orphan: it shares no history with
`main`, is never merged, and holds no kernel code.

**Rule: append, never rewrite.** A number that turns out wrong gets a dated
line under it that says so. A new day is a new file.

## What is here

| path | what |
|---|---|
| `days/<date>.md` | one entry a day: what was measured, what was picked, what landed with before and after, what looked slow and was left |
| `kernel/` | kernel measurements, one file per reading, named by date |
| `ci/` | CI measurements, one file per reading, named by date |
| `tools/` | the scripts that produced them, so a reading can be repeated |

The work itself goes through the repo's own trackers (`work/perf/` for the
kernel, `work/ciw/` for CI) and lands by ordinary pull requests to `main`.

## Starting a new day

1. Read the newest file in `days/`, then its "Left" list.
2. Take the nightly table (below) and compare the newest rows **on the same CPU
   model** with the last ones. A step above about 10% that both CPU models
   agree on is a regression: find it first.
3. Take the CI reading and compare with the last one in `ci/`.
4. Pick, fix, and measure the same way before and after.

## How each measurement is made

### Kernel, nightly (stopwatch, hosted runner)

`docs/perf-data/criterion/*.json` on `main`: the nightly's own benchmark,
one file a night. `python3 tools/kernel_nightly_table.py` prints it as a table
(it reads `/home/claude/cad`; change the path at the top if your clone is
elsewhere). The runner's CPU changes from night to night: EPYC 9V45 is about
twice as fast as EPYC 7763. Compare rows of one CPU model only. Two runs on one
model differ by 3 to 10%.

### Kernel, instructions (exact, any machine)

`tools/scn/` runs the benchmark's own scenarios without criterion and without
`editor-core`, so it builds in a few minutes. Build one copy per kernel tree:

```
git worktree add --detach /somewhere/tree-x <commit>
tools/scn/build.sh /somewhere/tree-x /somewhere/scn-x
RAYON_NUM_THREADS=1 /somewhere/scn-x/target/release/scn validate 300    # µs per iteration
tools/scn/count.sh /somewhere/scn-x                                    # instructions per iteration
```

`count.sh` uses callgrind and reports instructions per iteration, which repeat
to well under 1% and do not depend on the machine. Compare those across days.
The stopwatch is only for same-machine, same-hour comparisons.

Two rows take a size and answer how a chain of cuts grows: `holes N` cuts N
holes one after another (stopwatch), and `onecut N` cuts one more in a plate
that has N. Count `onecut` with
`valgrind --tool=callgrind --toggle-collect='*run_cut*' <scn> onecut N 1`;
`count.sh` does not suit either.

Three rows mesh a body that is built once (since 2026-12-24): `mesh-washer`,
`mesh-torus` and `mesh-plate`. They print the triangle count, so a row that
draws more is told from one that got slower; `count.sh` suits them. Meshing
also runs in parallel, so time them at 1 and 4 threads too: a cost on the
calling thread alone hides in the one-thread count.

callgrind counts `rep stosb` (how a large `memset` is written) once a byte, so
a function that clears large arrays reads far too high. Time it (2026-12-26).

### CI

`tools/ci_fetch_runs.py` then `tools/ci_fetch_jobs.py` read the Actions API
with `gh` (set `SINCE=<date four days back>` and `SINCE_JOBS=<UTC time a day back, like 2026-12-21T21>`) into `/root/work/ci/*.json`; then

- `ci_last_job.py`: wall time of pull-request runs of `ci.yml` from creation to
  completion, how long they waited for a first runner, and which job finished last;
- `ci_run_stats.py`: wall time per day for `ci`, `closure` and `probe`;
- `ci_job_stats.py`: job minutes and medians by job name.

The repo's own bar: 15 minutes at most for a pull request and usually under 10
(25 for one that touches `geom-core`, `geom`, `geom-brep` or `topo`), and the
nightly's alarm fires when the day's median passes 20.
- `ci_steps.py "<job prefix>" [n]`: median minutes of each step of a job;
- `ci_step_trend_fetch.py <first day> <last day>`, then `ci_step_trend.py`: the
  same by day, which shows a build that grows (2026-12-28);
- `lint_steps_local.sh <tree> <target with the third-party crates> <scope|all>`:
  the lint job's clippy and rustdoc steps from the tree's own `ci.yml`, timed on
  this box; `cargo_timings.py <target> <n>` reads a `--timings` report.

- `kshard.sh <tree> <target> <log>`: the build of `test (kernel)` from the tree,
  timed (2026-12-29). It and the scripts below read `/root/work/kshard.env`:
  copy `tools/kshard.env` there. `monostat.sh` counts what a crate's library
  generates code for, and `abtopo.sh` times `topo`'s library in two trees in turn.

### The nightly, test by test (stopwatch, hosted runner)

`tools/nightly_tests.py <dir> <night a> <night b> <eps>` compares each test's
seconds in two nightly suites (since 2026-12-29). Download the job logs of both
runs with `gh api repos/evgunter/cad/actions/jobs/<id>/logs` first and name them
as the script says. Do this every day: a test that goes from 3 seconds to 3
minutes shows here and in no benchmark row.

`tools/hist.py` puts six nights side by side, scaled to one machine's speed, by
`P=<pattern>`, by what grew most (`G=<n>`) or by what is slowest (`K=<n>`), at
`E=default` or `least` (2026-12-31; edit its nights first). It shows what
yesterday's pair of nights hides: a test that has been slow for three nights.

`tools/one.sh <bin> <test> <secs>` runs one test alone from a built test binary,
from the crate's own folder, and `tools/fastset.py <tree> <target> <out>` runs
the fast set from binaries built already (listed in `<target>.bins`).

`tools/hosted_vs_nightly.py` and `tools/hosted_cmp.py` put a test's seconds on
hosted pull-request runs beside the nightly's (2027-01-01). The two build their
libraries at different levels, so the ratio is no forecast of a change of level.

### The nightly's archive build (sampled rustc-minutes, hosted runner)

`tools/archive_samples.py` adds up the rustcs that the build job's log names once a
minute, by crate (2027-01-01). To try a level here: `tools/nbm.sh` builds test
binaries at the nightly's profile with `tools/timerustc.sh` timing each rustc, and
`tools/nine.py <out> - <crate>=<binary>…` runs the nightly's tests of each, one
process a test, CPU seconds beside the nightly's. Edit their paths first.

### Finding where a cost is

`tools/cgdiff.py <profile a> <profile b> yes 30` lists the functions whose
inclusive instructions grew most between two callgrind profiles (`no` for
self cost); `tools/cgself.py <profile> 30` lists one profile's own.
A profile is `valgrind --tool=callgrind --callgrind-out-file=<out>
<scn> validate 20` with `RAYON_NUM_THREADS=1`.

`tools/samptop.sh <bin> <test> <first s> <n>` prints the innermost frames of n
stacks of one test (edit the tree it runs in first).
`tools/stacks/` does it in bulk (2027-01-01): `samp.py` takes stacks of one test,
`an.py` and `an2.py` count the functions in them, `under.py` what is under one, and
`callers.py` who calls it.
`tools/samp.sh` samples the stacks of one running test with gdb, and
`tools/cells.sh` counts the cells each point inversion reads (both hold paths of
this box; edit them first).
