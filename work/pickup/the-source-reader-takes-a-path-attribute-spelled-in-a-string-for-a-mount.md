---
id: the-source-reader-takes-a-path-attribute-spelled-in-a-string-for-a-mount
kind: issue
title: test_utils::source's unread-site check reads topo live.rs's string literal "#[path = \"" as a #[path] mount it cannot follow, so topo's recourse roster is red on its harness
status: dispatched
opened: 2026-12-03
priority: P1
cost: E
branch: pickup/source-reader-path-literal
---


Filed by GREEN (lane `green-p1-batch-a`, PR 8086) while closing
`work/green/main-red-topos-recourse-roster-misses-five-indirect-sites`.

## Measured

`topo::all recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`
(slow set), on GREEN's probe runs 47094980035 and 47099847072
(`roster_violations`, `crates/topo/tests/recourse_roster.rs`):

```
source the reader does not walk: live.rs:2470: neither a `#[path = …]` mount nor an `include!` of a data file: let Some(rest) = l.trim().strip_prefix("#[path = \"") else {
```

`crates/topo/src/live.rs:2470` is code that looks for test-only
`#[path = "..."]` modules, by matching the text `"#[path = \""` in a string
literal (from `478c953818`, 2026-11-23). `mounted_under`
(`crates/test-utils/src/source.rs`, about line 2137) is handed this as an
unread site. It reads the line in the code-and-literals view, sees no mount
or `include!`, and refuses. The literal is the reader's false positive, not
a mount. Earlier assertions in the roster stopped first, so this showed
only once they were listed.

## Held by

`test_utils::pinned_red::row` at every ε row around the topo roster's test,
pinned to the `live.rs:` / `neither a `#[path = …]` mount` text. While it
holds, any other violation the roster meets is hidden too, so this row is
P1.

## Done when

The reader stops taking a `#[path` spelled inside a string literal as a
site, the pin comes out, and the roster reads whatever else is owed.
