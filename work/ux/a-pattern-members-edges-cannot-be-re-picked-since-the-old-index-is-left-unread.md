---
id: a-pattern-members-edges-cannot-be-re-picked-since-the-old-index-is-left-unread
kind: issue
title: a re-pick of a fillet's edges on one member of a pattern is refused, as an unnamed variable that nothing reads
status: closed
opened: 2026-12-23
priority: P2
cost: M
branch: ux/easy-picks
closed: 2026-12-24
pr: 10254
---


## Finding

Found by `ux/small-ends`, and seen on main at `896619002` with
`crates/viewer/examples/drive.rs` (1280×800): a box of 60 by 40 by 30 mm,
`Pattern tool…` > `linear` > `Commit pattern`, then one upright edge of the
second member filleted. On the fillet, `Reads (Place 1)` > `Re-pick tool…`,
another edge of the same member picked, `Commit re-pick`:

> workspace: document … refused to save: persist: invalid snapshot: an
> unnamed variable has no name and nothing reads it, and a variable with no
> name is one something reads

Nothing is changed, and no other pick does better, so the edges of a fillet,
a chamfer or a shell on one member can be chosen only once.

The selection reads the member at an index, which is an unnamed variable. The
write of the new selection (`DocEdit::SetParam` at the operand slot,
`SessionOp::Repick`) mints an index of its own and leaves the old one in the
document with no reader, which the snapshot check refuses
(`SnapshotError::AnonymousVarUnread`,
`crates/editor-core/src/persist/check.rs`). A subtraction's kept body, read
at an index by the seat itself, is re-picked without this
(`a_subtractions_kept_body_re_picks_onto_another_member_at_its_index`,
`crates/viewer/tests/combine_ops.rs`).

**Done when** such a re-pick lands, with a test that commits one:
`the_all_edges_door_loads_a_pattern_members_edges`
(`crates/viewer/tests/blend_authoring.rs`) opens the tool on a member's edges
and stops short of the commit.

## Closed (2026-12-24)

PR 10254. The sweep of unnamed variables counts and releases from one census, so an index that only a removed selection read goes with it.
