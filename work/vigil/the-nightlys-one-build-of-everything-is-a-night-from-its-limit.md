---
id: the-nightlys-one-build-of-everything-is-a-night-from-its-limit
kind: issue
title: The nightly's one build of every test took 216 of its 240 minutes, and every eps leg runs from it
status: open
opened: 2027-01-01
priority: P1
cost: M
branch: vigil/daily-0101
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

TRIALTABLE

## Tried and dropped: a lighter build

One build of everything at `47484b3620`, and then the same tests from each
archive and from that night's own, on one runner: the twentieths `hash:3/20` and
`hash:13/20` of the suite at each of the three eps.

| build | minutes | its tests, against the nightly's own |
|---|---|---|
| opt 2, cargo's crate-local LTO (the nightly's) | 214 | 1 |
| opt 2, no LTO | 115 | L2 |
| opt 2 libraries, opt 1 tests, no LTO | 109 | L2T1 |
| opt 1, no LTO | 67 | 1.25 to 1.38 |
| opt 1 libraries, opt 0 tests, no LTO (the PR gate's) | 35 | 1.27 to 1.92 |

The builds are one run each, on different runners, so their minutes are less
exact than the tests' ratios. The legs take 857 runner minutes a night, so a
tenth on them costs 86. Opt 2 without LTO about breaks even, and every other
build loses. It is no answer either: a test nearer its own end, 30 minutes, would
be the next to stop, and on 1-1 two passed in 21 to 24
(`die_composed_tour`, `every_poked_crowns_crossing_faces_are_never_read_embedded`). The split
costs no test any time.

## Done when

A scheduled nightly has an archive from all three builds, with an hour to spare
on each, and `full suite coverage` is green.
