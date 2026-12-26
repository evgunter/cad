---
id: two-bent-pipe-rows-cost-seconds-in-the-fast-set
kind: issue
title: Two bent-pipe rows of step-import cost 12 s and 1.5 s in the fast set, whose ceiling is 1 s
status: open
opened: 2026-12-26
---


`a_bent_pipe_round_trips::a_joint_whose_arcs_are_stated_opposite_ways_is_one_circle`
and `…::walls_whose_section_circles_agree_within_eps_are_joined`
(`crates/step-import/tests/a_bent_pipe_round_trips.rs`) run in the fast
set and are not in the slow set of `.config/nextest.toml`. The hosted
closure job, which is outside the gate, is red on them wherever a PR's
closure reaches `step-import`: 11.9 s and 1.5 s against a ceiling of 1 s
(PR 9980's run on 2026-12-26, which merges main in).

They are main's. On main alone (`375d56e15f`), one local machine, two
runs each: 48.4 and 49.5 s, and 6.7 and 6.4 s. PR 9980's branch, cut from
an older main, runs the second in 4.0 and 4.3 s and does not have the
first. That difference was not looked into: whether main got slower at
the second row since is open.

Main has since given both their slow-set entries (`.config/nextest.toml`),
so the closure job is no longer red on them.

**To do**: find what the first spends its time on. If that is the import
and not the row, it is a cost a user pays.

Signed: (READREACH orchestrator)
