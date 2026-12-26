---
id: main-red-every-way-the-reach-ends-at-a-dual-is-red-at-1e-6-and-the-least-eps
kind: issue
title: Main red: every_way_the_reach_ends_at_a_dual_is_its_bases fails at 1e-6 and at the least ε
status: closed
opened: 2026-12-25
priority: P1
cost: E
refs: [two-blend-reach-rows-are-red-at-an-eps-of-1e-6]
closed: 2026-12-25
---

`crates/sweep/tests/review_reach_on_values.rs`,
`every_way_the_reach_ends_at_a_dual_is_its_bases` fails on main at
`50bf234ecb` at `CAD_TOLERANCE_EPS=1e-6` and at 1.37e-12 (run locally on a
clean checkout), and in the hosted run of PR 10953.

At both, `Slot(0.8721320343559642, 0.9121320353559642)` at 0.3 wants "in
band" and gets a decided `FaceClearance`, a margin of -1.7e-5 against a band
of 1e-6 to 1e-5, and of -1.4e-9 at the least ε. At 1e-6 `Bored` at 0.3 wants
"spent" and gets a `FaceClearance` at a margin of 0; at the least ε the other
slot case gets a `RingClearance` at -1.4e-9.

The slots' depths look to be fixed lengths that sit in the band at 1e-9
alone. That is read off the margins and is not checked in the row's source.
`work/scalar/two-blend-reach-rows-are-red-at-an-eps-of-1e-6.md` holds two
rows red for what looks like the same reason.

**Done** when the row holds at the three ε.

## 2026-12-25 (GREEN, lane B, PR 11093)

Born red: run locally at PR 10894's merge `62b8bc499ba`, which landed the row, it
fails at 1e-6 and at the least ε with main's readings. Pinned red at both rows at
main's reading on SCALAR's
`the-reach-at-a-duals-slot-reads-a-fixed-depth-red-at-1e-6-and-the-least-eps` (P2).
This row closes.
