---
id: a-sweeps-path-cannot-be-re-picked
kind: issue
title: the re-pick tool opens on a sweep's path and its commit is refused whatever is picked, as no body
status: closed
opened: 2026-12-23
priority: P3
cost: E
branch: ux/easy-picks
closed: 2026-12-24
pr: 10254
---


## Finding

Found by `ux/small-ends`'s
`what_the_tool_opens_on_writes_what_the_slot_reads`
(`crates/viewer/tests/re_pick_holds_its_read.rs`), on the corpus document
`path_sweeps`. A sweep's `path` row offers `Re-pick tool…`, and the tool
takes a path as its pick. The commit is then refused:
`DocSession::repicked` (`crates/viewer/src/session.rs`) gates every read that
is neither a profile's nor a member's as a body
(`require_read(.., NodeKindWanted::Body)`), and a path is no body. The path
the sweep already reads is refused in the same way.

**Done when** another path picked for a live sweep is read by it, and the
exemption for a path in that test is gone.

## Closed (2026-12-24)

PR 10254. A path is a kind that a seat can want.
