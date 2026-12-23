---
id: main-red-topos-recourse-roster-misses-crossing-search-rows-bounded-closure
kind: issue
title: Main red: topo's recourse roster reports the bounded closure's call in crossing_search_rows as an indirect site not listed
status: open
opened: 2026-12-23
---


Found by BOXFINISH's lane on PR 9878, in its slow set on head `790e0956b`
(main merged in at `7f16c7dfa7`). `topo::all
recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`
fails with one violation:

- `an indirect site not listed: injective/crossing_search_rows.rs: a_notched_plate_over_a_family_ends_at_its_verdict: plate`

PR 9878 does not touch that file. The row and its closure
(`crates/topo/src/injective/crossing_search_rows.rs:464`) came with PR 9857.
Neither the file nor the roster's list has changed for it on main at
`6bfdbfd02d`; the roster was not run on main alone.

**Cause (read).** The test's local closure `bounded` shares the token of the
declared `ConicRows::bounded` carrier, so the census reads its calls as that
carrier's, with `plate` where a name would be. `census.rs`'s point filter of
the same name is already listed for this (`SAME_NAMED`).

**Ask.** Rename the closure (`assert_bounded`, say), or list the site with
its reason in `crates/topo/tests/recourse_roster.rs`. Then run the roster:
it is in the slow set, so no per-PR gate would have caught this
(`work/green/a-src-change-that-moves-a-decide-site-skips-its-crates-recourse-roster.md`).
