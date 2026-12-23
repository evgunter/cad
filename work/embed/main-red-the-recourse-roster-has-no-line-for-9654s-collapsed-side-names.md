---
id: main-red-the-recourse-roster-has-no-line-for-9654s-collapsed-side-names
kind: issue
title: Main red: topo's recourse_roster has no line for PR 9654's SELF_INTERSECTION_COLLAPSE_SIDE and _MONOTONE
status: closed
opened: 2026-12-21
priority: P0
cost: E
refs: [9654, 9689]
closed: 2026-12-21
---

## Finding

PR 9654 (`embed/collapsed-side-certificate`, merged 2026-12-20) adds two
predicate names in `crates/topo/src/injective.rs`:

- `SELF_INTERSECTION_COLLAPSE_SIDE` (`:426`)
- `SELF_INTERSECTION_COLLAPSE_MONOTONE` (`:431`)

Both are read through `enclosure_sign_as` (`:1813`, `:1887`). Main's
recourse roster carries no line for either. So topo's `recourse_roster`
test reds on main.

The EMBEDGATE gate lane found this in the slow-set job of PR 9689, the
merge of main into `embedgate/gate`. Main's last nightly (12-20,
3cee88e99a) predates 9654, so no nightly has shown it yet. No open PR
or row names it.

## Fix

Add a roster line for each name, carrying the recourse the roster's
form asks for.


## Closed

The roster's const-carrier list now names both: `SELF_INTERSECTION_COLLAPSE_SIDE` and `SELF_INTERSECTION_COLLAPSE_MONOTONE` sit beside `SELF_INTERSECTION_MONOTONE` in `crates/topo/tests/recourse_roster.rs`. `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read` passes.
