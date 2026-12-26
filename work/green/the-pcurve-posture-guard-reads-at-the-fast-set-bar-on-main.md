---
id: the-pcurve-posture-guard-reads-at-the-fast-set-bar-on-main
kind: issue
title: topo pcurves::staleness_posture::every_mutation_door_declares_its_pcurve_posture reads at the 0.25 s fast-set bar on main and on hosted, so any PR that edits pcurves.rs turns it red
status: closed
opened: 2026-12-06
closed: 2026-12-24
priority: P2
cost: E
refs: [8362]
---


Found by EMBED's joint-lift unit (PR 8362). Drift evidence, filed here
since the PR that met it does not touch the row's module.

## Finding

Hosted run 47666530504 (PR 8362's head `42a1aecdf4`) failed the
fast-set cost bar on
`topo pcurves::staleness_posture::every_mutation_door_declares_its_pcurve_posture`:
0.255 s against the 0.25 s bar. That head edits
`crates/topo/src/pcurves.rs` (a module declaration), so
`scripts/check-fast-set-times.py --new-since` emits `topo:file:pcurves`
and every test under `pcurves::` counts as edited and meets the bar,
this one included. Its cost does not come from that diff:

Timed alone, `ci` profile, `CARGO_INCREMENTAL=0`, one box, three runs
each (nextest's reading):

| commit | runs |
|---|---|
| base `2862e689c` (main) | 0.265, 0.246, 0.311 s |
| head `42a1aecdf4` | 0.253, 0.245, 0.257 s |

So on main the row already reads at the bar locally, and any PR that
edits `pcurves.rs` (which declares every `pcurves` row module) meets it
there; a PR that does not is held only to the 1.0 s ceiling.

## What a fix needs

Read whether the row belongs in the slow set (it walks every mutation
door's source, `crate::source_walk::mutation_doors`) or whether its walk
can be made cheaper; either way time it on the gate first.

## Closed (2026-12-24, tracker clean-up): moot

`every_mutation_door_declares_its_pcurve_posture` is gone: each door carries a marker that `scripts/gates/mutation-doors.sh` holds (`f51b953b3`).
