---
id: no-row-holds-the-windows-left-when-a-supports-edge-runs-out-of-work
kind: issue
title: No row turns red where the grown reach drops what is left of a support's edge when its work runs out
status: open
opened: 2026-12-28
priority: P3
cost: E
---

`beside_the_trim` (`crates/sweep/src/blend/reach/grown.rs`) cuts an edge of a
support into windows and leaves out those shown past the trim. It reads up to
`CELL_BUDGET` windows for each edge, and keeps every window that is left when
they run out, so that the strip is still read against them.

**No row holds that.** On 409a6dbcbdb (PR 10488), the leftover windows were
dropped on purpose, and all 14 rows of
`crates/sweep/tests/a_grown_bands_reach.rs` stayed green (ε 1e-9). Either no
body there runs the edge out of windows, or another reading refuses first.
Which one was not looked into. No wrong answer of the code as it stands is known.

A body that would tell has a support's edge that runs along the trim for a
long way, with no other face crossing the fillet there.

## Done when

A row turns red under that fault, or it is shown that another reading always
refuses first and the code says so.
