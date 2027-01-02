---
id: the-process-wide-memo-store-is-written-by-hand-three-times
kind: issue
title: The process-wide memo store is written by hand three times
status: open
opened: 2026-12-26
priority: P3
cost: E
---

## The finding

A memo that threads share is read one way: lock, look, open the lock,
compute, lock, insert, with a poisoned lock read through because no entry is
ever half written. Three crates spell it by hand:

- `crates/geom-brep/src/memo.rs:187`, `read_shared` over a `Memo`: process-wide
  statics, a room in bytes (`patch_bound::CHART_SUPS`, 64 MiB), cleared whole
  before an entry that would pass it, and an entry larger than the room is
  held alone;
- `crates/geom-core/src/spline/compose.rs:687`, `large_weights`: a
  process-wide static, a room of `LARGE_WEIGHTS_MAX` values (64 MiB), cleared
  whole in the same way, but an entry larger than the room is not held;
- `crates/geom/src/memo.rs:47`, `Table::get_or`: a table on a spline, with no
  room.

Each is right as it stands, so nothing is wrong today. The cost is that the
locking rule and the room are each reviewed three times, and that the two
stores with a room treat an oversized entry differently with no reason given.

## What a fix is

One home that all three reach. `geom-core` is the only one that they all
depend on, so `Memo`, `read` and `read_shared` would move there, with one
answer for an oversized entry and a room that can be absent.

`four-memo-keys-are-spelled-by-four-writers` is its neighbour: that row is
the keys' writer (`Words`, in the same `memo.rs`), and this one is the store.
Found by PR 11513's review.
