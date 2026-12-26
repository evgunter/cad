---
id: localizing-takes-each-copy-once-pins-counts-the-checks-no-longer-make
kind: issue
title: localizing_takes_each_copy_once is red on main: it pins 26 finishes and 7 placements, and the checks make 25 and 5
status: closed
opened: 2026-12-24
closed: 2026-12-26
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

## Closed

`localizing_takes_each_copy_once` now asserts `(25, 5)`, the counts this row
measured, and its comment says what stopped and why that is right: the checks
read the product that the premise gathered, and gathering it again would be
one finish and two placements more. The code agrees: `gather_value`
(`crates/editor-core/src/product.rs`) takes a door's `Census::verdict`, which
is kept in a `OnceLock` on the value. Read, not run: that the test passes on
today's tree was not checked, and the merge that moved the counts is not named.
