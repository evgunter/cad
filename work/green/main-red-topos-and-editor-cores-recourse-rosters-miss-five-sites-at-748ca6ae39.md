---
id: main-red-topos-and-editor-cores-recourse-rosters-miss-five-sites-at-748ca6ae39
kind: issue
title: Main red: editor-core's recourse roster misses the const MATE_POINT_HELD (slow set)
status: closed
opened: 2026-12-23
priority: P2
cost: E
closed: 2026-12-24
pr: 10483
---


Found by BOXFINISH's PR 9853, running the rosters locally. Confirmed on
plain main `8247333d98` (2026-12-23), where `topo`'s roster was red too, on
four indirect sites. PR 9986 (`594c3d177a`) cured `topo`'s four, so one site
is left.

`crates/editor-core/tests/recourse_roster.rs`
`every_decided_name_is_read_and_every_site_is_listed`: a site names the
const `MATE_POINT_HELD` (`mate/coset.rs`), not declared a carrier.

**What done is.** The const declared a carrier, or the site listed with its
reason.

**Another on topo's roster (2026-12-23, seen on PR 10008, which touches
none of it).** `every_decided_name_has_its_door_and_every_site_is_read`
is red on a stale entry: `spline_composite_root_on` is listed as
`topo::boolean::BooleanError`'s and nothing in the crate decides it since
`93b54b7baf` ("a crossing's trim side is asked of its curve against the
edge"). Read off the message and the history; not run on main alone.

**And one that PR 9852 left (2026-12-23, seen on PR 10008 with that main
merged in).** `topo`'s row stops first on `curve_carrier_clear`, "nothing in
the crate's src decides it": `3216653cbe` made `geom`'s names enums, and the
roster looks for the string. Read off the message and the history; not run on
main alone.

**Beside it, `geom`'s seed list** (same day, same way):
`curves::on_carrier::rows::a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound`
is red because main's `READERS` lists `topo/src/clearance/part_distance.rs`
twice. Every other count agrees, so taking one of the two out is the cure.

**2026-12-24:** both rosters are deleted, `crates/editor-core/tests/recourse_roster.rs` and topo's: the names they read are variants of closed enums (`geom_core::decisions!`, PR 9460), so a site cannot name one that is not declared, and none of the roster reds above has a test left to report it. `geom`'s `READERS` lists `topo/src/clearance/part_distance.rs` once now.
