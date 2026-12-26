---
id: localizing-takes-each-copy-once-pins-counts-the-checks-no-longer-make
kind: issue
title: localizing_takes_each_copy_once is red on main: it pins 26 finishes and 7 placements, and the checks make 25 and 5
status: open
opened: 2026-12-24
priority: P2
cost: E
---

`crates/editor-core/tests/product_finishes_once.rs`,
`localizing_takes_each_copy_once`, in the slow set, fails on main at
`195e40faa3` (2026-12-24, local, opt 0, run alone):

```
left: (25, 5)
right: (26, 7)
```

The nightly at `b5f71c32d` (05:23 that day) did not name this row in its annotations,
so what moved the counts landed between the two. The row's own reading
is that a copy taken per pair makes 15 placements, so fewer than the pin
is not that defect. Its other assertions hold: at least three pairs
interfere and each overlap is bounded. Whoever takes it finds what
stopped placing two of the copies, says whether that is right, and pins
the count again.

Found by PERF's own-pairs lane while running the slow gather rows. It was
run with main's own `crates/topo/src` in the tree, and fails alike.
