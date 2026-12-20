---
id: a-joint-pinned-in-one-slab-only-runs-past-seventeen-minutes-on-the-gate-after-mains-merge
kind: issue
title: A joint pinned in one slab only runs past seventeen minutes on the gate after main's merge, where main's spline-wall certificate cleared the other pinned-corner rows
status: open
opened: 2026-12-20
priority: P1
cost: E
refs: [a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate]
---


## Finding

`sweep::all pinned_corners_at_the_loft_door::a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one`
(`crates/sweep/tests/pinned_corners_at_the_loft_door.rs:188`) is the one
row of the gate's nine `CollapsedChart` reds that main's spline-wall
certificate did not clear. The nine were moved here from EMBED's
`a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate`,
which main closed in PR 9654.

On EMBEDGATE's merge of main into the gate (PR 9689), at the default ε
and dev profile, alone with the other eight:
- the other eight pass in 0.2 s to 3.8 s;
- this one was still running after 1,020 s, and was stopped.

It is not in the slow set, so the kernel job runs it at every ε. In PR
9561's kernel job (154966698003) it was red at the default ε, 1e-6 and
1e-12 with the rest.

## Fix

Name where the run spends its time (untraced: which loft of the row, and
which question), then place it on the row that owns that reading.
