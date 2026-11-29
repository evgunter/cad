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
store (`crates/editor-core/src/eval/store.rs:188`) holds one entry per
key in a `HashMap` (`store.rs:191`) and drops nothing until the drive
ends: no bound, no eviction. What it costs, as the unit's reviewers
measured it:

| study | store off | store on |
|---|---|---|
| docm9 directed search, one thread | 670 MB RSS, 62.5 s | 902 MB (+35%), 49.9 s |
| planted notch (158 leaves, 605 entries) | 75 MB | 128 MB (+71%), about 88 kB an entry |
| two-band plate | 213 MB, 139.6 s | 225 MB, 11.7 s |

docm9's range search ends with 34 entries, 8 of them refusals
(`NodeStoreSize`, `store.rs:231`).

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
