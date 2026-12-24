---
id: census-decides-under-bool-pair-gap-unaudited
kind: issue
title: The narrow phase's K names bool_pair_gap, bool_pair_axis and bool_pair_normal have no row in the predicate-dimension audit
status: open
opened: 2026-10-10
priority: P4
cost: E
---

The boolean's narrow phase (`crates/topo/src/separating.rs`) decides under
the K names `bool_pair_gap` (metres), `bool_pair_axis` and
`bool_pair_normal`, and the census backstop asks it too, with its pad
subtracted. `docs/predicate-dimension-audit.md` has no row for any of the
three. It names `bool_pair_gap` only in passing, in note F61 and in a
curve-pair row.

**Owed:** a row for each: its dimension, its comparand and lever, and that
the census reads the first with the pad subtracted.

Found in PR 4550's review. The row also asked for entries in the
symbolic-tier census, which is no longer kept (`symbolic-tier-census`,
closed).
