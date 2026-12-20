---
id: main-red-the-lily-lanterns-tessellation-table-reads-1166-and-2692-against-826-and-1860
kind: issue
title: main red: the lily lantern's tessellation table reads 1166 and 2692 against pins of 826 and 1860
status: open
opened: 2026-12-15
priority: P1
cost: E
refs: [8359, 9335, 9423]
---


Found by EMBED on PR 8359's hosted run, 2026-12-15, and reproduced on main's own tree.

## What

`demos/tour/tests/lily.rs:742`, `lily::review_probes::finding_13_tessellation_table_reproduces`, fails on main `0f3e8f91ec`. The run was local, with `cd demos/tour && cargo nextest run --cargo-profile ci-tour --profile ci`. Only the lantern moves:

| row | pin (`lily.rs:701-702`) | main `0f3e8f91ec` |
|---|---|---|
| `lily_lantern` at 5e-3 | 826 | 1166 |
| `lily_lantern` at 2e-3 | 1_860 | 2692 |

The stem (188, 476), the arch (1472) and both leaves (5254) read their pins.

PR 8359's hosted `demos (tour + wild)` job (152780006453, head `930704b12a`) reads the same counts. That head differs from the previous one, `d209a77ebd`, whose tour job was green, only in `.config/nextest.toml`.

## Why main's CI did not see it

Main's push runs skip the demos jobs. The candidates' own PR runs did not read the tour either:
- PR 9335 (`tesslane/ev-one-division`, mesh sizing: a face's rims and its lattice divide the turn about its axis once) skipped both demos jobs on its last head (`c70ffa8c85`);
- PR 9423 (`tesslane/hand-back`) skipped or cancelled them.

Both merged between `745c581352` and `0f3e8f91ec`, along with ten merges that do not touch meshing.

**Bisected (EMBED's wedge lane, 2026-12-15): PR 9335's merge alone moves the lantern.**

| main tree | finding_13 | lantern at 5e-3 / 2e-3 |
|---|---|---|
| `745c581352` | pass | 826 / 1860 |
| `256183aaf2` (`3bb4a9d8fe^1`, just before #9335) | pass | 826 / 1860 |
| `3bb4a9d8fe` (#9335's merge) | FAIL | 1166 / 2692 |
| `0f3e8f91ec` | FAIL | 1166 / 2692 |

## What it asks

The lane whose change moved the lantern re-baselines the two pins with the reason, as the comments above them do, or fixes the meshing if the new count is a regression. PR 9335 changes how a face's rims and lattice divide the turn about its axis, and the lantern's walls are turned. Until then, every PR that runs the tour job reads this red, and it does not block their merge (an inherited red).

**Who owes it.** The rule is that the lane that caused a main red owes its fix. TESSLANE's sitting ended at `3bb4a9d8fe` with every lane session archived (`work/tesslane/log.md`, 2026-12-15), and PR 9335's session no longer resolves, so there is no lane to summon. The debt stands here for TESSLANE's next sitting, or for GREEN to route.

## The gate carries it (2026-12-20, EMBEDGATE)

`demo-tour::all lily::review_probes::finding_13_tessellation_table_reproduces`
(`demos/tour/tests/lily.rs:742`) is red the same way on `embedgate/gate`:
the lantern reads 1166 and 2692 against the pins 826 and 1860. That is PR
9561's `demos (tour + wild)` job 154966698050, and a local run on gate
`10dca666b7` with only the demos root's `max_decisions` fix. It is this
row's red, carried. No gate row is filed.

