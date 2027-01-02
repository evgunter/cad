---
id: the-nightlys-one-build-of-everything-is-a-night-from-its-limit
kind: issue
title: The nightly's one build of every test took 216 of its 240 minutes, and every eps leg runs from it
status: closed
opened: 2027-01-01
priority: P1
cost: M
branch: vigil/daily-0101
pr: 12413
closed: 2027-01-02
---

`nightly.yml`'s `full-suite-build` compiles every test binary of the workspace
on one 4-core runner, and the ten legs of the full suite run from its archive.
Past its limit there is no archive, and no slow test is read at any eps.

| nightly | main | job, minutes | swap peak |
|---|---|---|---|
| 52231440220 (12-28) | `2d867c8eb8` | 127 | 18.2 GB |
| 52457101177 (12-29) | `ea04d42367` | 152 | 18.1 |
| 52686364831 (12-30) | `e530b1350b` | 156 | 21.8 |
| 52908211335 (12-31) | `aa5957bb76` | 179 | 20.7 |
| 53094285099 (1-1) | `47484b3620` | 216 | 27.1 of 35 |

Some of that is the runner's speed, which varies by up to 1.7 times, and some is
main's growth.

## What changed

Each of the gate's three test shards (`scripts/ci-filter.py`, `test_shards`)
builds on a runner of its own, at the same settings. Each eps row has legs for
each build's tests, 14 in all. `full-suite-coverage` joins the three listings,
so a row still has to report every test of the workspace, and it checks the
slow set's names, which the build did. The attribution's retry takes each red
from the archive that holds it. The wasm32 check has a job of its own.

The three builds at `47484b3620`, the night's own commit (run 53198987295):

| build | minutes | swap peak | runner |
|---|---|---|---|
| `app` | 117 | 18.0 GB | Xeon 8573C |
| `sweep` | 66 | 6.7 | EPYC 7763, the slowest kind |
| `kernel` | 43 | 11.7 | Xeon 6973P-C |

Together they take 226 runner minutes, and the one build 135 to 216. The legs
start 99 minutes earlier than on 1-1. No test's own time changes.

## Tried and dropped: a lighter build

One build of everything at `47484b3620`, and then the same tests from each
archive and from that night's own, on one runner: the twentieths `hash:3/20` and
`hash:13/20` of the suite at each of the three eps.

| build | minutes | its tests, against the nightly's own |
|---|---|---|
| opt 2, cargo's crate-local LTO (the nightly's) | 214 on the night; 135, 144, 147 on one kind of runner | 1 |
| opt 2, no LTO | 115, 118 on that kind | 1.08 to 1.19 |
| opt 2 libraries, opt 1 tests, no LTO | 109 on that kind | 1.10 to 1.17 |
| opt 1, no LTO | 67 | 1.25 to 1.38 |
| opt 1 libraries, opt 0 tests, no LTO (the PR gate's) | 35 | 1.27 to 1.92 |

That kind is the EPYC 9V45 (runs 53180360466 and 53195202265), where leaving LTO
out saves about 25 minutes. The legs take 857 runner minutes a night, so a
tenth on them costs 86. The two lightest builds are one run each, on other
runners. A slower test is also nearer its own end, 30 minutes: on 1-1 two passed
in 21 to 24 (`die_composed_tour`,
`every_poked_crowns_crossing_faces_are_never_read_embedded`).

## Done when

A scheduled nightly has an archive from all three builds, with an hour to spare
on each, and `full suite coverage` is green.

## Closed (2027-01-02)

Nightly 53253741203, the first with it: the builds took 96, 54 and 39 minutes,
each at least 143 under the limit, and `full suite coverage` read all 36,327
tests in every row. The suite took 3.2 hours from its first build to that check,
where the night before took 5.8. The attribution retried nine of its ten reds,
each from the archive that holds it.
