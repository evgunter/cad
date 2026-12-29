---
id: main-red-the-interval-corpus-digest-moved-with-pr-10738
kind: issue
title: Main red (slow set): m10_p_fence's Interval corpus digest moved with PR 10738
status: closed
closed: 2026-12-26
pr: 11632
opened: 2026-12-26
priority: P1
cost: E
refs: [main-red-the-interval-corpus-moved-after-6fac834e-with-f64-unmoved]
---


## What

`crates/editor-core/tests/m10_p_fence.rs`
`the_interval_corpus_holds_sectcones_move_unjudged` (slow set) is red on main
at the default ε. It reads

    (0xba9f_bf0b_7e2e_6b2c, 0xa26d_afd3_becd_a778)

and pins `(0xd062_b52e_53a0_b0e2, 0xcda0_b9ee_cd8a_9636)`. It is in the
k-lint dev-probe job of nightly 51731502766 (`977a256b551`), and reads the
same on main at `fb0b155c24e`. The job of nightly 51517239357
(`b5f71c32d3e`) passed it.

**The value first appears at PR 10738** (`0845273507e`, BOXFINISH, "An edge
against a plane is asked whether it lies along it, by its two ends first").
Bisected over the first-parent merges that touch the crates, from
`b5f71c32d3e` to `5a6536dcda2`: the pin holds at `1f366e5a71e`, the last such
merge before it, and the value above is read at the merge and after it.

Not looked at: which documents moved, and whether each moved enclosure is
inside the one it had. `main-red-the-interval-corpus-moved-after-6fac834e-with-f64-unmoved`
asks the same of an earlier move.

## Done when

The nodes that moved between `1f366e5a71e` and `0845273507e` are named and
judged, and the pin is re-taken with that reason or the move is mended.

Filed by the ONECOPY orchestrator.

## Closed (GREEN, lane C, PR 11632)

**A deliberate move, judged and re-pinned.** Every document's `Interval` nodes and points were
dumped on both sides of PR 10738 (merge `0845273507e`; first parent `1f366e5a71e`) and on main
`a34ef6678bf`. Only `boss_union` moves: three of its 34 points, all on the top plane `z = 0.8`.
Each one's `x` and `y` enclosures hold bit for bit, and its `z` enclosure's low end rises two
ulps, from `0.79999999999999971` to `0.79999999999999993`, inside the one it had. No node's
outcome moves, and no other document's points do. Main reads what the merge reads.

PR 10738 reads a line's end on a plane by one shared height. It is the change that moved the
mesh's "pipe cut on a tilt" pin by one ulp and the tour impeller's points. The pin is now main's
value, with that line and the old pin beside it. The sibling row
`main-red-the-interval-corpus-moved-after-6fac834e-with-f64-unmoved` is an earlier move and stays
open.
