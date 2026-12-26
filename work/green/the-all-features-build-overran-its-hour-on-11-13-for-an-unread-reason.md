---
id: the-all-features-build-overran-its-hour-on-11-13-for-an-unread-reason
kind: issue
title: The nightly all-features build is killed every night (exit 143 or a lost runner), so that suite never runs
status: closed
opened: 2026-11-14
priority: P2
cost: M
closed: 2026-12-25
pr: 11196
---

## Now (2026-12-24, tracker clean-up)

The repeat both rows waited for is here, every night. `suite under --all-features
(default eps)` on the six scheduled nightlies of 12-18 to 12-23 (jobs API):

| night | run | how it ended |
|---|---|---|
| 12-18 | 50231795263 | runner lost after 75 min |
| 12-19 | 50448586029 | `build` step, exit 143, 21 min |
| 12-20 | 50585610945 | `build` step, exit 143, 27 min |
| 12-21 | 50735113468 | runner lost after 71 min |
| 12-22 | 50980679397 | `build` step, exit 143, 22 min |
| 12-23 | 51255719130 | `build` step, exit 143, 28 min |

So the suite under `--all-features` has reported nothing on a scheduled night since at least 12-18.
The shape is the shared build's before PR 9593: memory pressure that takes the runner
with it (likely, not read off a log). PR 9593 gave that build a cgroup of its own and
20 GB of swap, and it has finished every night since. This job has neither.

Band P3 → P2 (2026-12-24): it is no longer a rare overrun, but a job that reports
nothing.

**What to try.** The same cgroup and swap for this job's `build` step.

**Done (VIGIL, 2026-12-25, PR 11196).** Both, by the shared build's own script
(`scripts/capped-build.sh`), and test crates at opt-level 0. Tried hosted before
the merge (runs 51829945343 and 51836987974): the build finished in 43 and 32
minutes, paging 11.8 and 11.4 GB, and the suite ran 23,384 tests in 4, all
passing but two that `main-red-*` rows already hold. On one 4-core box, 15 GB
and 10 GB of swap, the build takes 3,922 s as it was and 1,636 s with the test
crates at opt 0, and the suite 235 and 208 s.

The history follows.

Filed by GREEN's `green/nightly-jobs` lane (2026-11-14).

## What

`suite under --all-features (default eps)`'s `build` step took 40, 38,
32, 44 and 32 minutes on the nightlies of 11-07 and 11-09 to 11-12, and
on 11-13 (run 43371638371, job 131708851478) was still running when its
60-minute step limit stopped it. That job's log returns 404, so what the
step was doing then cannot be read.

Until 2026-11-14 that step was `cargo nextest run --no-run`, which also
runs every test binary's `--list` (strace, nextest 0.9.140), so the
overrun was either the compile or a listing
(`nightly-all-features-build-hung-once-with-a-test-binary-running`, merged below).
The step is now `cargo test --no-run` alone, and nextest's listing is
its own bounded step, which names the binary where it can.

The other candidate is memory. Built locally on 4 cores and 15 GB with
the nightly's env and feature list (the tree at `f42cadd6`), `rustc` for
`sweep`'s `tests/all.rs` peaked at 5.9 GB, with 11.9 GB in use on the
box; one attempt that shared the box with other work was killed for
memory on that same unit. `ubuntu-latest` has 16 GB, so a night where
that unit overlaps the other large test crates would swap rather than
fail, which would read as a slow build.

## What would settle it

The next overrun, if there is one, now lands on a step that does one
thing. If it is the build: that night's log, read for which units were
compiling at the limit, and the runner's memory (`free -m` in a step
before the build would record it). If it is the listing step, it names
the binary.

## Merged from `nightly-all-features-build-hung-once-with-a-test-binary-running`

Filed by `green/gate-trust` (2026-10-28) while it measured the new
`suite under --all-features (default eps)` nightly job through a
temporary push-triggered copy on `green/nightly-selftests-allfeatures`.

### What

Run `40727704860` (job `122955329544`, head `b22a3fac`) is the second
of three runs. Its `build` step printed `Finished … in 31m 06s` at
17:08:51, then printed nothing more until the job's 150-minute timeout
cancelled it at 19:07:21. The runner's cleanup then reported two
orphans: `Terminate orphan process: … (cargo-nextest)` and `… (all-eac264c8dffa2498)`.
So a test binary was executing inside a step that runs
`cargo nextest run … --no-run`, which should build and not execute
anything.

The runs before and after it, on the same command, did not hang:

- Run `40720990736`, with `--all-features`: build 33 min, then the suite.
- Run `40751709384`, with the final feature list and head `48de690a`:
  build 27 min, then 14 008 tests passing in 87 s.

The only change between the hung run and the green one was adding step
timeouts.

### Why it matters, and what is in place

Once is not a pattern, but a silent two-hour hang is the most expensive
way a nightly row can fail. The row now carries `timeout-minutes: 60` on
`build` and `30` on the suite, so a repeat reds within the hour, naming
the step.

### What would settle it

On a repeat, read which binary `all-eac264c8dffa2498` is: `cargo nextest
list --message-format json` maps binary ids to hashes. Then check whether
nextest 0.9.140 executes a test binary under `--no-run`; listing it for
`--list` is the only reason it would. A `--list` that blocks would point
at a static initialiser in that binary.

### Where it stands (2026-11-14, GREEN `green/nightly-jobs`)

**Where: answered.** nextest 0.9.140's `run --no-run` executes every test
binary twice, `--list --format terse` and then with `--ignored`
(`strace -f -e execve`). So the binary running inside the step named
`build` was being listed.

**Why the listing blocked: unknown.** On today's tree nothing blocks:
all 34 test binaries of the all-features build (the tree at `f42cadd6`,
built locally with the nightly's env and feature list) list in 0.2 s
together. The hang has not been seen since 10-28.

**What a repeat now shows.** The `build` step only builds. A step of its
own runs nextest's listing under a 10-minute bound; if that blocks or
fails, `scripts/list-test-binaries.py` lists each binary one at a time,
from its package's directory, and names any that does not finish. It
cannot reproduce nextest's own environment or nextest listing several
binaries at once, and says so when nothing blocks in its own pass.

This row stays open until a repeat is read there, or until enough
nightlies pass without one to call it gone.

The 11-13 overrun of the same step (no log) is
`the-all-features-build-overran-its-hour-on-11-13-for-an-unread-reason`.
