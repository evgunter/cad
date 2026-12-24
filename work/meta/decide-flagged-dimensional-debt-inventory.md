---
id: decide-flagged-dimensional-debt-inventory
kind: issue
title: Dimensional-debt inventory — the decide_flagged sites left (F13, F14, F16, F42, F44, F45)
status: open
opened: 2026-08-06
refs: [213, 501, 502, 2063]
priority: P4
cost: E
---

Ev's ask on PR 213 (2026-08-06): the `decide_flagged` debt needs
scheduling. Each flagged site decides a margin whose dimension is not
honest, and retires when its family gets its metering (a per-kind lever,
or a restatement).

`docs/predicate-dimension-audit.md` holds each row's analysis and lists the
debt exactly, and `crates/geom-core/tests/flagged_census.rs` reds a flagged
call whose row the ledger lacks. So this row holds no count; it keeps the
debt on the board. At 2026-12-24 there are six sites:

| row | site |
| --- | --- |
| F13 | `crates/geom-brep/src/pcurve_cache.rs`, the cone chart's nappe cosine |
| F14 | `crates/editor-core/src/eval/wire.rs`, a turn against the whole turn |
| F16 | `crates/editor-core/src/measure.rs`, an assertion's bound |
| F42 | `crates/sweep/src/skin.rs`, a path carry's station |
| F44 | `crates/topo/src/replace_face.rs` |
| F45 | `crates/topo/src/boolean/slit.rs` |

F2, F6, F7, F10, F15 and F22 are retired. Each remaining site retires as a
rider on a unit that already touches its family. The row closes with the
last one.

- 2026-12-24 (tracker clean-up): cut to what remains; the earlier surveys
  are in this file's history.
