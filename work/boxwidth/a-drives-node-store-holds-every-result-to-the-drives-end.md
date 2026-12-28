---
id: a-drives-node-store-holds-every-result-to-the-drives-end
kind: issue
title: A drive's node store holds every result to the drive's end
status: open
opened: 2026-11-29
priority: P2
cost: M
---

Left by the node-store unit (`boxfinish/node-store`). A drive's node
store (`crates/editor-core/src/eval/store.rs`, `NodeStore`) holds one
entry per key in a `HashMap` (its `slots`) and drops nothing until the
drive ends: no bound, no eviction. What it costs, as the unit's
reviewers measured it, three separate measurements:

- **The planted notch**, one drive: 158 leaves, 605 entries, peak RSS
  75 MB with the store off and 128 MB with it on (+71%), about 88 kB an
  entry. This is the one figure here that is a store's size per entry.
- **The two-band plate**, one drive: 213 MB → 225 MB peak, 139.6 s →
  11.7 s.
- **`docm9_range::the_directed_search_proves_ground_on_the_plate_the_level_drive_cannot`**,
  one thread: the test process's peak RSS 670 MB off, 902 MB on (+35%),
  wall 62.5 s → 49.9 s. That test runs a `RangeSearch` AND a level
  `drive()`, so its peak is the process's and not one store's: the
  range search's store ends at 34 entries (8 refusals, `NodeStoreSize`),
  which at the notch's rate is a few MB, and most of the rise is likely
  the level drive's store. Not split by measurement.

**Under eviction**, the drive's `decisions` total
(`crates/editor-core/src/drive.rs`, `Total`) does not move: it is read
off what each leaf's results hold, one record per `StoreKey`, and a
result evicted and built again lands under the same key with the same
counts (the debug check in `Total::absorb` holds it to that). What
moves is the split between results built and results served: an
evicted result's next reader builds it, so built counts grow and served
counts shrink by the same number, and the store's `entries` at the end
is no longer the number of distinct results.

**Done when** the store holds what a drive will read again under a
stated bound (entries or bytes), with eviction that keeps the total as
above, and the three studies above measured again under it.
