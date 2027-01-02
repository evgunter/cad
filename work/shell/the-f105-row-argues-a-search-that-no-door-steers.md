---
id: the-f105-row-argues-a-search-that-no-door-steers
kind: issue
title: Ledger row F105 argues a search, and its one site reads through check_unlogged, which no census counts as one
status: open
opened: 2026-12-30
priority: P2
cost: E
---


`crates/geom-core/tests/flagged_census.rs`,
`every_shipped_site_cites_a_ledger_row_that_exists`, has been red at every ε since
**SHELL PR 12068** (an opened shell's mode, merge `0cecaa5f80e`):

```
the ledger:
F105 states `**Kind: search.**` and no door that says so cites it
```

F105 (`docs/predicate-dimension-audit.md`, "SHELL's words for a flat wall with no
place to end") states `**Kind: search.**`. Its one site,
`topo/src/shell.rs` `ends_square`, reads through `k_stats::check_unlogged(..,
"F105")`. The census asks that a row arguing a kind be cited by a door of that
kind (`steer`, `steer_at`), or sit under one of the scopes that take a run off the
log (`unlogged`, `unlogged_but_escalations`, `dropped_under`, `trial`).
`check_unlogged` is neither. F75, which the row names as its like, is carried by
`k_stats::unlogged("F75", ..)`, a scope, and passes. The same PR's
`ShellOpen` wire also wrote `deny_unknown_fields` inside a `#[serde(..)]` split
over lines, which blinded the attribute census
(`deny_unknown_fields_census::the_walk_still_sees_every_attribute_site`). GREEN
wrote that attribute on its own line, so that census is green again.

GREEN (lane C, round 17) pinned the ledger census at every row on F105's words.

## Done when

F105's site and its row agree: it is carried under a scope the census counts, as
F75 is, or the row argues the kind its door has. Then the pin comes off.
