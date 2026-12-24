---
id: the-tilted-rods-other-spins-row-runs-past-two-hours-at-1e-12-locally
kind: issue
title: germ_tilted_rod's other-spins row is red at the default ε and 1e-6, and times out at 1e-12
status: open
opened: 2026-11-04
priority: P2
cost: M
---


Filed by SPLICE's `splice/spiric-on-cap-plane` lane, from its Phase 0
measurement on main at `7072c784`.

## Finding

`crates/sweep/tests/germ_tilted_rod.rs`
`other_spins_and_steeper_tilts_refuse_at_their_germs` (in the slow set,
`.config/nextest.toml`'s `ci` filter) was run alone, on one cloud
session box, with `cargo nextest run -p sweep --test all -E
'test(other_spins_and_steeper)'`, one ε row after another. A probe
`eprintln!` printed at the slit pass's unread rider; it was not
committed.

| ε | wall time | outcome |
|---|---|---|
| 1e-9 (default) | 2096.6 s | PASS |
| 1e-6 | 486.0 s | PASS |
| 1e-12 | > 2h18m (8280 s), single-threaded at 100% CPU | killed unfinished; it had not yet reached the β 0.6 poses, where the 1e-9 and 1e-6 runs first reach the slit pass's unread rider |

The nightly's `full suite (eps 1E-12, slow set included)` job does run
it: run 41779026337, job 126438971955, at `63cbd7c3`. It is not among
that job's 33 failures, and the job's nextest summary is 3982.7 s for
17798 tests run in parallel. So on hosted hardware the row completes at
1e-12 in under about 66 minutes. The captured log tail does not reach
its own PASS line, so its own time there is not read.

What to settle:

- whether the 1e-12 row's cost is the test's own, for example a
  bisection or march that deepens with the band and runs at least 4×
  the 1e-9 time, or the box's;
- why 1e-9 costs four times 1e-6 here, when the poses and the stops are
  the same at each row.

A single row near an hour at one ε puts the nightly's 120-minute
`full-suite` timeout within reach.

## Evidence: one pose's union alone (2026-11-04)

`germ_tilted_rod::the_steeper_tilts_union_stops_by_identity` runs only
`h ∪ c` at β 0.7, at both spins. It was timed on the same session box,
alone:

| ε | time |
|---|---|
| 1e-9 | 92.5 s |
| 1e-6 | 23.1 s |
| 1e-12 | 680.3 s |

So one union costs about 7× more at 1e-12 than at 1e-9, and about 4×
more at 1e-9 than at 1e-6. The whole table runs 40 such cells. The cost
grows with the band's tightness in the boolean itself, not in the test
harness.

## On the hosted runner (2026-11-14, GREEN `green/nightly-jobs`)

The nightly's 1e-12 leg is where this row's cost lands. Its own times,
from each leg's `full-suite-junit-<eps>` report:

| nightly | head | 1e-12 | default | 1e-6 | 1e-12 leg wall |
|---|---|---|---|---|---|
| 43561237293 (11-14) | `ff2b5f5d` | 2447 s, PASS | — | — | 115 min |
| 43371638371 (11-13) | `e36675c1` | 1953 s, PASS | 236 s | 89 s | 90 min |
| 43161026932 (11-12) | `da77d875` | 2923 s, PASS | 444 s | — | 117 min |
| 42965378060 (11-11) | `b2916558` | still running at 2760 s when the leg's 120-minute limit cancelled it | — | — | cancelled, no report |

On 11-11 and on 11-09 (42567046151) the whole 1e-12 leg ran into its
120-minute limit and reported nothing for any 1e-12 test. This test was
about a third of the leg's wall time on 11-13 and two fifths on 11-12.

The nightly now runs the 1e-12 row as three shards under a 105-minute
budget, with this test among twelve started first in its shard, so the
leg finishes and reports with this cost as it is. The cost itself is
this row's: at 2923 s it alone is 46% of a shard's budget, and a slower
kernel path or runner moves that shard first.

Moved from TCOST to GREEN on 2026-11-20, by `git mv`, when TCOST merged into GREEN: TCOST held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one GREEN carries.

## Merged from `main-red-five-sweep-slow-rows-no-open-row-holds-at-b196687e2b` (2026-12-24)

That row held five reds of 2026-12-06. This is the one that nothing else holds:
`germ_tilted_rod::other_spins_and_steeper_tilts_refuse_at_their_germs`
(`crates/sweep/tests/germ_tilted_rod.rs`), default ε. At β 0.5 and 0.6, each spin
reads five `loop guard Torus × Cylinder` refusals where the row wants another
sequence. The nightly of 2026-12-23 (run 51255719130) is still red on it at the
default ε and at 1e-6, and it passes the 1,800 s limit at 1e-12.

## 2026-12-24: the row is four

`sectarms/guard-two-implicit-faces` builds the poses that the row refused,
and splits it: `a_rod_whose_seam_crosses_the_lens_builds_under_every_op`,
`a_steeper_rod_…`, `the_steepest_rod_…` and
`the_lens_beside_the_rods_seam_refuses_every_op`. At opt 1 on a 4-core
box at 1e-12, side by side, they took 2753, 1263, 1281 and 753 s, so the
first is still a shard's longest and could be split by spin. All four are on
the slow list and are
started early under the ci profile.
