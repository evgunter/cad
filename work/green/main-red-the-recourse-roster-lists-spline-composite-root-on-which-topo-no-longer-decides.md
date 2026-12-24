---
id: main-red-the-recourse-roster-lists-spline-composite-root-on-which-topo-no-longer-decides
kind: issue
title: Main red: topo's recourse roster lists spline_composite_root_on, which nothing in topo decides any more
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P1
cost: E
---

`topo::all recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`
fails on a clean main at `ee46b62508`:

> `spline_composite_root_on` is listed as topo::boolean::BooleanError's, but
> nothing in the crate's src decides it — a stale entry

It is a slow-set row, so a PR meets it only where its diff names or edits
the row (PR 9891's hosted run 51335424318 did).

**Cause.** `93b54b7baf` ("a crossing's trim side is asked of its curve
against the edge", in main since before `bd98fd0c44`) took out topo's one
decision under the name, and left the entry. Read from its diff, not
bisected.

**Owed.** Take the entry out of `EXCEPTIONS` in
`crates/topo/tests/recourse_roster.rs`, after checking whether topo can
still raise the name through geom-brep's composite reading
(`crates/geom-brep/src/curve_face/composite/walk.rs`, `ROOT_ON`). If it
can, `decision_words` in `crates/topo/src/boolean/mod.rs` keeps its arm; if
not, that goes too. Check `spline_face_root_on` with it: the same commit
took out a decision under that name.

## Closed (2026-12-23)

Both entries are out (the second in `78da75f8eb`). Both names are still raised to `topo` from
geom-brep (`curve_face/composite/walk.rs`'s `ROOT_ON` and
`curve_face/spline_face.rs`'s admission), so `decision_words` keeps its two
arms. The roster passes with them out.
