---
id: a-dual-over-interval-passes-a-described-edge-its-base-refuses-in-band-at-1e-12
kind: issue
title: At ε 1e-12 Dual<Interval> builds a path sweep's turn past an edge description its Interval base refuses in band, and refuses later at its finish
status: open
opened: 2026-12-22
priority: P2
cost: M
---

Found by GREEN lane D on 2026-12-22, sorting nightlies 50735113468 and 50980679397.

## What

`editor-core::all review_replay_switch_rows::a_dual_over_interval_stands_where_interval_stands` (`crates/editor-core/tests/review_replay_switch_rows.rs:89`, its body at `:107`, PR 9610's review row) is red at ε 1e-12 and green at 1e-9 and 1e-6. It was born red: it fails with the same text at `b972cd0bff`, three PR merges after PR 9610's (`5d91573fd7`), and at main `4a8d1258f4`. The PR gate runs a slow row at the default ε only, so no run before the nightly read it there.

One node parts, `path_sweeps`' turn (`RecipeNodeId` ordinal 72):

- **`Interval`** refuses at leg 2's edge description: `DescriptionUncertified { edge: Minted, error: Escalated { check: MappedSource … predicate: "carrier_matches_mapped_source" } }`, margin `[0, 1.0140788532468717e-12]` against the band's zero of `1e-12`.
- **`Dual<Interval>`**, bound to no record, passes that edge and refuses the finished turn: `NotFinished`, three `pcurve_envelope` findings, at edge `21v1`'s row on surface `7v1` and at half-edges `42v1` and `44v1`, margins `[0, 1.2418e-12]` twice and `[0, 1.2936e-12]`.

Both scalars refuse the node, and both margins stand within 1.3 of the band's zero, so no wrong body is built. What the row claims is that a dual stands where its base stands, and here the two read one edge's description differently.

## Where the readings are taken

- `carrier_matches_mapped_source` is asked in two places: of a declared carrier in `mapped_source` (`crates/geom-brep/src/certify.rs:5052`) and in the scaffold arm of the edge certificate's walk (`:6501`). Both decide through `check_residual` (`:5092`). The refusal does not say which of the two leg 2's edge met.
- `pcurve_envelope` is decided in `envelope_verdict` (`crates/geom-brep/src/pcurve_cache.rs:9253`).

## Not read

Why the dual passes the `carrier_matches_mapped_source` reading at leg 2: whether its base bracket is narrower there (another spelling of the same sum), or the check is not asked of a dual build.

## Fix

Trace the reading at both scalars. If the dual's base bracket is the `Interval` one, the check is skipped or decided otherwise at a dual, and the switch's claim is short by one door. If the brackets differ, make them one spelling, or re-state the row to hold a refusal to its node and its class within the band. Then lift the pin.

The row is pinned red at 1e-12 (`test_utils::pinned_red::row`) on this item.

Reproduce: `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p editor-core --ignore-default-filter -E 'test(=review_replay_switch_rows::a_dual_over_interval_stands_where_interval_stands)'` (passes under the pin; remove the pin to see the parting).

## 2026-12-24: at the least ε, 1.37e-12, both scalars stop on one reading

`Interval` passes the mapped source there and refuses edge `21v1`'s envelope on surface `10v1`, `[0, 1.4369e-12]`, as it describes the edge. `Dual<Interval>` refuses the same enclosure at the same edge and surface, at its finish. So the node still parts, on where the refusal is raised and no longer on what is read. Main at `bdca7df337` reads the same at that ε. The row's pin reads this stop.
