---
id: main-red-the-bounds-census-misses-sweeps-not-regulated-in-the-blend-battery
kind: issue
title: Main red: geom-core bounds_census every_sole_bracket_bound_door_is_in_the_roster finds sweep blend/battery.rs's impl<T: Bounds> NotRegulated<T> unrostered
status: closed
opened: 2026-12-14
priority: P2
cost: E
closed: 2026-12-15
---

Filed by SCALAR's orchestrator on the report of the `scalar/the-door-takes-the-enclosure` lane (PR 9200), whose hosted runs met it red. Not re-run by the orchestrator.

`crates/geom-core/tests/bounds_census.rs`
`every_sole_bracket_bound_door_is_in_the_roster` finds a sole-bracket site the roster does not list: `impl<T: Bounds> NotRegulated<T>` in `crates/sweep/src/blend/battery.rs` (line 325 on main `2144867498b`). The impl landed with e25af302451 (the spine-token review fixes, 2026-12-13). The roster lists three other sites in that file (`classified`, `holds_enclosures`, `measured`, `bounds_census.rs:352-374` on main), but not this one.

**Carried by CONIC's PR 9165** (`conic/poly-sweep`, open). Its diff edits `battery.rs` and adds the roster line, and its review checks that line's text (CONIC's log, 2026-12-13 10:07Z). This row closes when 9165 merges with the line, or when a smaller PR lands the line first if 9165 is held back. Whoever lands it reads the impl and writes the roster's `why` from the code: the `why` says what the bracket read is for, not what the census needs.

Until then, every PR whose diff seeds geom-core runs the census and meets this red. Such a PR annotates the red at merge with this row's id.


## Closed

Landed with CONIC's PR 9165 (`conic/poly-sweep`), which added the roster line for `impl<T: Bounds> NotRegulated<T>` (`crates/geom-core/tests/bounds_census.rs:406`). That PR did not close this row. PICKUP re-ran `every_sole_bracket_bound_door_is_in_the_roster` on main ed8829da5 on 2026-12-15 and it passes.
