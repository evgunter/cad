---
id: main-red-the-recourse-roster-lists-spline-composite-root-on-which-topo-no-longer-decides
kind: issue
title: Main red: topo's recourse roster lists spline_composite_root_on, which nothing in topo decides any more
status: open
opened: 2026-12-23
priority: P1
cost: E
---

`topo::all recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`
fails on a clean main at `ee46b62508`:

> `spline_composite_root_on` is listed as topo::boolean::BooleanError's, but
> nothing in the crate's src decides it — a stale entry

It is a slow-set row, so a PR meets it only where its diff names or edits
the row (PR 9891's hosted run 51335424318 did).

It passed at `bd98fd0c44` (2026-12-23, SECTARMS's merge of PR 9817 with
main). Not bisected. Merges between the two that touch topo's sources: PRs
10045, 9953, 9982, 10020, 9971, 10001, 10014, 10017 and 10047.

**Owed.** Find the merge, and say whether topo still raises the name
through geom-brep's composite reading
(`crates/geom-brep/src/curve_face/composite/walk.rs`, `ROOT_ON`), as
`decision_words` in `crates/topo/src/boolean/mod.rs` supposes. If it does,
the census has lost sight of the site; if not, the entry goes
(`crates/topo/tests/recourse_roster.rs`, `EXCEPTIONS`), and the words too.
