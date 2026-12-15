---
id: main-red-m10-5-a-band-costs-the-larger-of-its-bounds-holds-at-the-root-6de718b29
kind: issue
title: main red: editor-core m10_5_clearance_interval::a_band_costs_the_larger_of_its_bounds_not_their_sum at 6de718b29, the lower bound holds at the root where the row asks a depth refusal
status: closed
opened: 2026-12-12
priority: P2
cost: C
closed: 2026-12-15
pr: 9430
---

Found by the one-walk unit (PR 8456) running `editor-core`'s whole suite
on the merge base `6de718b29` and on the branch merged with it: red on
both with the same text; no open row names it (`work/clear/log.md`'s
2026-12 entry is the last that touched the row's bounds).

## Measured

`crates/editor-core/tests/m10_5_clearance_interval.rs`, line 1589, the
row's first bound (`≥ 0.5 − 2·escalate` at a depth dial of six):

```
the lower bound runs out of depth: HOLDS over the whole box and both carrier windows
  1 candidate pair(s); 1 discharged (0 of them vacuously, off the face, 0 by a local certificate, 0 by kind), 0 violated, 0 within, 0 refused, 0 split, 0 abandoned
  0 reading(s) of the faces' regions decided (cells and witness stations)
  discharged at cell diameters 2.24499443206437 … 2.24499443206437 (deepest subdivision 0)
```

The row asks each bound to sit inside the depths' pads and refuse on
depth; the lower one now discharges at the root cell. The row was
green on `7a55603c9` in this unit's earlier run of the same suite, so a
change on main in `7a55603c9..6de718b29` moved what the root cell
decides (what a face proposes or the pad, `boxes::sweep_pad`, are what
the log entry warns move this row's answers). A slow-set row
(`.config/nextest.toml`'s slow list), so the PR gate did not run it.
Either the row's bounds move back inside the pads, as the log entry
moved them last time, or the move is the defect; the bisection over
that range is not done.

2026-12-13 (BOXFINISH's plain-box lane, PR 8496): reproduced alone on
main at `6de718b296` in a worktree of its own at the CI profile, the
same text, and in hosted CI's slow-set job on that PR. Besides the two
outcomes above, the move may be a discharge too eager: a lower bound
within the escalation band proved at one cell. Reading which is the
first thing the bisection's commit is asked.

## Closed with its P1 twin (PICKUP, 2026-12-15)

The same red as `main-red-a-band-costs-the-larger-of-its-bounds-runs-out-of-depth`,
which bisects it to PR 8948's radial reading and records why the lower
bound now holds at the root: a true bound read exactly, not a discharge
too eager. Both close on one PR.
