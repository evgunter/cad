---
id: main-red-the-endpoint-census-reads-clearance-at-71-and-injective-at-294-and-95
kind: issue
title: Main red: certified_endpoint_census reads topo clearance.rs at (71, 20) and injective.rs at (294, 95) where the roster pins (65, 20) and (292, 99)
status: dispatched
branch: embedchart/endpoint-census-repin
opened: 2026-12-06
priority: P1
cost: E
refs: [8328, 8336, 8348, 8364, 8377]
branch: embedchart/endpoint-census-repin
closed: 2026-12-06
pr: 8539
---


Filed by the BOXFINISH orchestrator, 2026-12-06, from the hosted run on PR 8364's merge ref (head `589e55e7d4`, job `test (kernel)`, step "test (the slow-set tests this diff adds or edits)"; the census is in the slow set and ran there because that diff edits the census file for another reason).

## What

`geom-core::all certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned` fails with "the certification endpoint-read census moved". Between the assert's `left` (the tree) and `right` (the roster in `crates/geom-core/tests/certified_endpoint_census.rs`) exactly two entries differ:

```
tree:   ("crates/topo/src/clearance.rs", 71, 20)   roster: (65, 20)
tree:   ("crates/topo/src/injective.rs", 294, 95)  roster: (292, 99)
```

PR 8364's diff touches neither file, and main's roster holds those pins today (`origin/main` at `70cd6219f6f`), so main is red on this row whenever the slow set runs.

## Cause, as far as read (not bisected)

The roster's two lines were last re-pinned by PR 8309 (`embedchart/grid-on-line`, merged 2026-12-05 15:22 UTC). Three merges after it touch one or both files and not the census: PR 8336 (`embedchart/opposite-quadrant`), PR 8348 (`embedchart/curve-ulp-past-v`) and PR 8328 (`embedchart/clip-end-k`). Six reads arrived in `clearance.rs`, none asking `is_certified()`; in `injective.rs` two reads arrived and four that asked no longer do (99 → 95), which is the direction the census exists to catch.

## Owed

By the lane that added them (`memories/agent-lane-operations.md`: the lane that caused a red owes the fix): disposition each new read at its site or put it behind an `is_certified()` ask, say what became of the four asks in `injective.rs`, and move the two roster lines with their notes. The class (a tree-wide census in the slow set runs on no PR that moves a site) is CIW's `tree-wide-source-censuses-in-the-slow-set-run-on-no-pr-that-moves-a-site`.

## Closed

PR 8539. Re-measured on main at `e0acee482`: (71, 20) and (323, 95). PR 8377 had added 29 more reads to `injective.rs`. No `is_certified()` ask was removed. The four `corner_cut` reads lost theirs because 8336 hoisted it into `chart_corners`, which admits only certified lines. The real gap was in 8377's corner stop: `plane_reading` and `corner_extreme` rebuilt intervals with `from_bounds` from values nobody asked, and `strip_empty` read the other edges' readings unasked. All three now refuse a reading that does not certify (`bounds`, `PastVertex::off_strip`, `PastVertex::places_line`), with red rows under each dropped ask. `clearance.rs`'s 6 are `corner_or_map`'s choice between two `certified_lift`-crossed readings of one vertex. The roster now pins (71, 20) and (317, 100). The PR body has the per-site table.
