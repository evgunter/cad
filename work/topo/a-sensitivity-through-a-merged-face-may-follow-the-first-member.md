---
id: a-sensitivity-through-a-merged-face-may-follow-the-first-member
kind: issue
title: A sensitivity through a merged face may follow the member that is listed first
status: open
opened: 2026-12-26
priority: P2
cost: M
refs: [answers-that-turn-on-something-the-kernel-picked]
---


Found by the TOPO orchestrator's search for answers that turn on something the kernel picked (2026-12-26, `122462aba6b`, eps 1e-9, through `pncad-py`). The list is `work/topo/answers-that-turn-on-something-the-kernel-picked.md`.

**Inferred, not run.** A face glued from two members keeps one member's record, by listed order (`crates/topo/src/one_record.rs`, `[topo.one-record.kept]`). At a dual scalar that record carries a tangent. So where the members' faces coincide now but move differently with a variable, the derivative read through the merged face (`crates/editor-core/src/stackup.rs`) would be the first member's.

**Do first:** probe it. Two blocks whose tops are level now, one of them driven by a variable. Read the sensitivity of the height in both orders. Close this if the order doesn't move it, or if the unproven coincidence is reported there already.
