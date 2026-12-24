---
id: a-failure-put-away-comes-back-over-a-rename
kind: issue
title: A failure's callout put away comes back when something its sentence names is renamed
status: open
opened: 2026-12-23
priority: P3
cost: M
---

## Finding

From the review of PR 10094 (2026-12-23). A callout put away is
remembered as `PutAway` (`crates/viewer/src/pane/viewport.rs:1019`). A
broken requirement's is its answer, so a rename of what it reads leaves
it away. A failure's is its line in the canonical notation
(`PutAway::Failure`, `viewport.rs:2978`), which names nodes and parts:
rename one that the line names and the callout comes back, though the
failure is the same. It is also not forgotten when the failure is fixed,
so the same failure met again later is not called out.

A failure has no typed identity to compare that leaves the names out: a
`NodeErrorKind` holds spoken nodes. The remedy wants one (its kind, its
site and its numbers), which is more than the line of code the
requirement's fix changed.
