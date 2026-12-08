---
id: blend-public-types-keep-two-or-three-public-paths
kind: issue
title: blend's public types keep two or three public paths, so tests import one concept set split across spellings
status: open
opened: 2026-11-29
priority: P4
cost: E
---


Found by the style review of PR 7867. That PR gave every type it moved
out of `blend/battery.rs` one public path (`sweep::blend::X`). The rest of
the battery's public surface still has two or three:

- `crates/sweep/src/blend/mod.rs:147` `pub mod battery;` together with
  `mod.rs:167` `pub use battery::{...}` exposes `BlendRequest`,
  `BatteryVerdict`, `run_battery` and `Convexity` both as
  `sweep::blend::X` and as `sweep::blend::battery::X`.
- `Convexity` is a re-export of `geom_brep::Convexity`
  (`battery.rs:204` `pub use geom_brep::Convexity;`). Inside the crate it is
  spelled two ways: `chain.rs:13` imports `geom_brep::Convexity`, and
  `open/planar.rs` and `reach.rs` import `battery::Convexity`.
- As a result, the tests import one concept set split across spellings.
  At PR 7867's merge, 28 import sites name these items through
  `blend::battery::` and 42 through `blend::`.

The fix: make `battery` `pub(crate)` (or stop re-exporting from it), pick
one path per item, and rewire the tests. It is mechanical, so cost E.
