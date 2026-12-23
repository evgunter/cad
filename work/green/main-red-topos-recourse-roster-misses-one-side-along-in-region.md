---
id: main-red-topos-recourse-roster-misses-one-side-along-in-region
kind: issue
title: Main red: topo's recourse roster misses the indirect site region.rs one_side_along
status: open
opened: 2026-12-23
priority: P1
cost: E
---


Met on BOXES' PR 10081 with main (`dbfc5f9a0b`) merged in, at each of
the three ε. `cargo nextest run -p topo -E 'test(recourse_roster)'`:
`topo::all recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`
fails with

- `an indirect site not listed: region.rs: one_side_along: row`

That PR's diff does not touch `crates/topo/src/region.rs`; the site came
with `2abbdb08f7`. Not run on main alone. The function forwards the name
it is handed (`crates/topo/src/region.rs`, `one_side_along`), as
`region.rs: side_at_closest_as: cross` does, which `INDIRECT` in
`crates/topo/tests/recourse_roster.rs` lists as `FORWARDS`. The roster
is a slow-set row, so no per-PR gate met it.
