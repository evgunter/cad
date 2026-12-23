---
id: main-red-the-recourse-roster-misses-region-one-side-along
kind: issue
title: main red: the recourse roster does not list region.rs's one_side_along, an indirect site
status: open
opened: 2026-12-23
---


`topo::all recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`
is red on origin/main `7f0c81b154`, run alone (`--ignore-default-filter`,
the default ε):

    panicked at crates/topo/tests/recourse_roster.rs:1226:5:
    an indirect site not listed: region.rs: one_side_along: row

`one_side_along` (`crates/topo/src/region.rs:586`) takes the predicate
name it decides as a `row: &'static str` parameter, so the roster reads
it as an indirect site, and its `INDIRECT` table
(`crates/topo/tests/recourse_roster.rs`, the `region.rs:` entries near
line 666) has no entry for it. It came in with `2abbdb08f7` ("topo: the
course is asked whether an edge stands clear of the leg …").

**Done when** the roster lists the site with the disposition its body
reads as (it forwards `row` to the decision, as `side_at_closest_as`
does), and the row is green on main.
