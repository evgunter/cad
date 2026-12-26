---
id: main-red-two-bent-pipe-import-rows-are-over-the-one-second-bar
kind: issue
title: Main red on 12-26: two bent-pipe import rows are over the one-second bar
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P1
cost: E
---

Read off PR 11374's hosted run 51918082184, `test (kernel)`. That PR changes no
Rust. Both rows are `step-import::all a_bent_pipe_round_trips::`, on main since
PR 10588, whose own last run was cancelled:

- `a_joint_whose_arcs_are_stated_opposite_ways_is_one_circle` costs 11.8 s alone
  hosted;
- `walls_whose_section_circles_agree_within_eps_are_joined` costs 1.5 s.

Built from main `0fba6315d2c` on one 4-core box and run alone they take 11.7 s
and 1.5 s, against the 1.0 s that `scripts/check-fast-set-times.py` holds. So
every run that tests `step-import` is red.

**Done** when each is faster, or in the slow set beside the file's other eight,
by whoever knows what it proves.

## Closed (2026-12-26)

Both went to the slow set in `e3d78f9f145`. Their cost was the search that
`exch/stand-off-starts-from-the-closed-form` cuts short: on one 4-core box they
now take 2.0 s and 0.45 s.
