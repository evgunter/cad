---
id: main-red-the-flagged-census-never-ends-since-pr-9245
kind: issue
title: The flagged census never ends since PR 9245: source-scope resolves a glob's head through the globs beside it, again at every step
status: closed
opened: 2026-12-23
priority: P1
cost: E
closed: 2026-12-23
refs: [9245, 9976]
branch: green/source-scope-use-paths-end
pr: 10019
---

`geom-core`'s
`flagged_census::every_shipped_site_cites_a_ledger_row_that_exists` does
not end on main: it was stopped after 15 to 25 minutes in three
checkouts, and took 12 s before. It is in the slow set, so no PR gate
runs it. SECTARMS bisected main's first-parent merges to `10324d64ab`
(PR 9245). The open PR 9976 carries another row for the same defect,
filed from `readreach/early-forms`.

## Cause

`crates/source-scope/src/lib.rs`, `Reader::head_in_node` (line 842 at
`9fd4c9ebb5`) with `Reader::path_from` (line 772). To place a path's head
that a scope does not declare, `head_in_node` resolved the path of every
glob of that scope, and a glob's own head was looked up in the same
scope, so through the same globs again. Only the 64-step cap on a chain
(`FOLLOW_DEPTH`) ended it. Three steps make one round, so `k` globs whose
heads the file does not declare inline cost about `k^21` reads: it ends in
principle, and not in practice.

Of the tree's 3955 `.rs` files, one sets it off:
`crates/topo/src/pcurves.rs`, whose five `pub use <file module>::*;`
(`decision`, `lift`, `mint`, `site`, `tier3`) stand side by side. They
were there before PR 9245. That PR gave the file its first fn body
(`fitted_row_for_tests`), so its first names to resolve.

## Closed

An import's or a glob's path is resolved once, when its scope is built
(`Reader::settle`), and every lookup reads the result; a lookup reads a
module that globs lead to twice, or back to, once. No depth cap is left.
Imports that lead only to one another, and imports that rest on them, are
kept as written, and the crate's docs say so.

The census ends in 18 s at opt 0. Four rows in
`crates/source-scope/tests/scopes.rs` hold it, three of them red on the
reader before. Read before and after, the other 3953 files whose text did
not change give the same events to the byte.
