---
id: main-red-a-try-builds-exactly-where-the-door-does-costs-three-seconds-in-the-fast-set
kind: issue
title: Main red (cost bar): a_try_builds_exactly_where_the_door_does takes 3.2 s in the fast set
status: closed
opened: 2026-12-24
priority: P1
cost: E
closed: 2026-12-24
pr: 10546
---

## Finding

`blend::build::tests::a_try_builds_exactly_where_the_door_does`
(`crates/sweep/src/blend/build.rs:1030`), which came with PR 10309, costs
3.156 s alone and 5.003 s in the parallel pass, on a runner at 1.000x the
median one. The bar for a fast-set test is 1.0 s
(`scripts/check-fast-set-times.py`), so `test (kernel)` is red on the bar for
any PR whose run selects sweep's library tests, though every test passes.

Seen on PR 10384 (head `0f924b9b721`, the hosted `test (kernel)` job of 2026-12-24),
which edits nothing under `crates/sweep/src/blend`.

The test asks every edge alone, every cap and every edge at once of a
twelve-sided prism, at several sizes, of the try and of the door.

## Fix

Fewer sides or sizes, if what it guards still goes red without them; or the
slow-set entry the script prints:
`binary_id(sweep) & test(=blend::build::tests::a_try_builds_exactly_where_the_door_does)`.

## Closed (2026-12-24)

The test is in the slow set as it is. Its twelve sides are what it is about, so it was not made smaller.
