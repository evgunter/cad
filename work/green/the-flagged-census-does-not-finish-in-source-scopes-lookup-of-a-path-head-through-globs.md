---
id: the-flagged-census-does-not-finish-in-source-scopes-lookup-of-a-path-head-through-globs
kind: issue
title: The flagged census does not finish: source-scope looks a path's head up through globs, and the lookup branches
status: closed
opened: 2026-12-23
priority: P1
cost: E
closed: 2026-12-23
pr: 10019
---


Found by `readreach/early-forms` running geom-core's whole suite.

**Measured**, on main `e2082bc52b` plus that branch (whose diff is in
`geom-core/src/sym*`): `geom-core::all
flagged_census::every_shipped_site_cites_a_ledger_row_that_exists` ran
19 minutes of CPU at opt 0 and was stopped, and 200 s at opt-level 1 and
was stopped. With main's own `crates/geom-core/src` in the tree it was
still running at 60 s (opt 0), as with the branch's. `Cargo.toml`'s note
on `syn` has the census at tens of seconds, and
`work/ciw/fast-set-tests-over-one-second-are-not-enforced.md` at 0.41 s.
It is in the slow set, so no PR gate runs it. Not read: whether the
nightly is red on it.

**Where it is.** Three stacks, 15 s apart, are all in `source_scope`'s
`Reader::head_in_node` → `path_from` → `head_in_scopes` →
`head_in_node`, many levels deep. A name a node does not hold is looked
for through each of its globs, each glob's own head is looked up in the
same node, and that lookup asks the node's globs again, bounded only by
`FOLLOW_DEPTH` (64). A module with two or more globs whose head it
cannot place would branch at every level (read, not proven to be the
trigger).

**Not located:** the shipped file that triggers it, or the merge that
brought it.

## Closed (2026-12-23, PR 10019)

Fixed on main, which filed and closed the same defect as
`main-red-the-flagged-census-never-ends-since-pr-9245`.
