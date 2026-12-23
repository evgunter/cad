---
id: main-red-topos-recourse-roster-lists-spline-composite-root-on-which-nothing-decides
kind: issue
title: Main red: topo's recourse roster lists spline_composite_root_on, which nothing in the crate's src decides
status: open
opened: 2026-12-23
---

`crates/topo/tests/recourse_roster.rs`
`every_decided_name_has_its_door_and_every_site_is_read` panics at
`crates/topo/tests/recourse_roster.rs:1276`:

```
`spline_composite_root_on` is listed as topo::boolean::BooleanError's, but nothing in the crate's src decides it — a stale entry
```

**Measured** on `e60fa93642` (`readreach/plain-spellings` with main at
`344dffef6e` merged in), 2026-12-23. That branch never names the
predicate. The test was not run on main itself: at `344dffef6e` the
entry is at `crates/topo/tests/recourse_roster.rs:224`, and the name's
one use left in `crates/topo/src` is the match arm that spells its
recourse (`crates/topo/src/boolean/mod.rs:588`), which decides nothing.
At `d35fffba5b` a row of `crates/topo/src/contain/reach_rows.rs:72` also
named it, and there the test stopped earlier, on unlisted sites that
main has since listed.

**What closes it**: the entry goes from `EXCEPTIONS`, if the name is
still `geom-brep`'s alone to decide. Why the PR gate let it through is
`a-src-change-that-moves-a-decide-site-skips-its-crates-recourse-roster`.
