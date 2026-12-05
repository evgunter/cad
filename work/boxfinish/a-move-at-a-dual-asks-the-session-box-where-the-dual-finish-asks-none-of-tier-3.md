---
id: a-move-at-a-dual-asks-the-session-box-where-the-dual-finish-asks-none-of-tier-3
kind: issue
title: A move at a dual asks the session box (Replay::moved_by) though the dual finish asks none of tier 3: a far brick finishes at Dual64 and is refused only when moved
status: open
opened: 2026-12-05
priority: P2
cost: E
---


Found by a designer weighing `a-replay-finish-admits-a-body-the-builds-own-finish-refuses` (2026-12-05), by reading and one run: a brick at z = 1e30 is refused at `f64` (`OutsideSessionBox`) and finished at `Dual64`; `Replay::moved_by` (`crates/topo/src/finish.rs`) then asks the session box at the dual, a tier-3 family, where the dual's finish asks none.

By that row's definition a finished body at a dual is one whose value channel its build of record finished, and the record's own move of the same bits already asked the session box, so the ask at a dual decides nothing a dual may decide (DUAL-DESIGN DL3). In production it can never refuse first: the record refuses the node before the dual runs it.

**First step: read why the ask is there** (`Replay::moved_by`'s "Two logs" doc; `MOVE_LOGS_ITS_ASK`). If it exists so the two lanes' decision logs line up, either the code says it is a logged repeat of the record's decision and not a gate, or the parity moves to the record. If it has no such reason, a move at a dual asks nothing.

Waits on Ev's answer to that row's `[ev]` PR only for its final state's wording; the reading can be done before.
