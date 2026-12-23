---
id: a-lens-kind-at-its-first-ends-arm-has-no-row
kind: issue
title: second_order::kind read at its first end's arm survives the link's rows: no lens fixture decides only at the longer of two end reaches
status: open
opened: 2026-12-11
priority: P3
cost: M
---


Found by the fix pass of the link's departure unit (PR 8333, item 3, the mutant re-plant). `link::second_order::kind` (`crates/topo/src/link/second_order.rs`, `fn kind`) reads a lens pair's signs at the least extent of its two ends and of the second sector's rays (`.fold(ends[0].0.arm(), LeverBounds::min)`). The mutant that reads at the first end's arm alone (`.fold(ends[0].0.arm(), |a, _| a)`) passes every row of topo's `link::`, `census::` and `cover::` sets.

A row needs a lens whose ends differ in reach and whose bends decide only at the longer one: two carriers tangent at the point to second order, so the rise `b` between the sheets is small enough that `b·l²/2` is Zero at the short end's reach and decided at the long one's. The lens fixtures (`link::lens_rows`: `rod_and_bore`, `quarter`, `lens`, `leaning`) build carriers whose bends differ at first order, where `b` is decided at any arm; a lone lens does not read (`Curved(Unreadable)`) without its partner closing the link.

Wanted: that fixture, the row red under the mutant, both end orders.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
