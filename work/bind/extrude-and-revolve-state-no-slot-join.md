---
id: extrude-and-revolve-state-no-slot-join
kind: issue
title: Extrude and revolve declare no SlotJoin: wire_extrude and wire_revolve read slots by name, outside the content key's read-off-the-declaration rule
status: open
opened: 2026-12-05
priority: P3
cost: E
---


Found by the correspondence designers (2026-12-05). `Distance`↔`ExtrudeDistance` and `RevolveAngle`↔`RevolveAngle` have no `SlotJoin` (`crates/editor-core/src/verbs/sweep.rs`), so `wire_extrude`/`wire_revolve` (`eval/wire.rs`) read the slots by name, and the content key's `feed_scalar_join` does not cover them. This is harmless today: neither parameter feeds a stored field (`param_source.rs` tests). Either declare the joins, or narrow `crates/verbs/README.md` V3's "every correspondence states its join". (BIND orchestrator)
