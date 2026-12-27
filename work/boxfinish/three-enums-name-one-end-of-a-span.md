---
id: three-enums-name-one-end-of-a-span
kind: issue
title: geom-brep has three enums for one end of a span, all named SpanEnd
status: open
opened: 2026-12-24
priority: P3
cost: E
---

- `curve_face::end_root::SpanEnd` (`Start`, `End`).
- `pair_section::SpanEnd` (`Start`, `End`).
- `curve_pair::span::SpanEnd` (`Start`, `Stop`).

Each says the span's first parameter or its last. `crates/topo/src/boolean/reduce.rs` uses the
first and the third side by side. Found by PR 10819's review.

**Owed.** One enum, at the span's home (`curve_pair::span`), read by all three.
