---
id: main-red-the-flagged-census-never-ends-since-pr-9245
kind: issue
title: Main red: geom-core's flagged census of shipped sites never ends since PR 9245
status: open
opened: 2026-12-23
---


`flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`
(`crates/geom-core/tests/flagged_census.rs`) does not end: killed after
25 minutes of CPU at opt 1, on main's tree and on branches that hold it.
A run that includes the row sits until its time limit.

**Bisected** (2026-12-23, one binary read against each tree, over 30 s
taken as not ending) over main's first-parent merges that touch `crates/`,
`6fbcbd9eca` (12 s) to `82c8b566b3`: it turns at `10324d64ab`, PR 9245.

**Where it spins:** resolving `use` paths. The stack is
`source_scope::Reader::path_from` and `Reader::head_in_node`
(`crates/source-scope/src/`) calling each other through `head_in_node`'s
closure, dozens of frames deep. Which file's imports set it off is not
known; PR 9245 adds several modules and glob imports.
