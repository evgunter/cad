---
id: a-mate-on-a-pattern-member-cannot-be-struck
kind: issue
title: a mate reading one member of a pattern cannot be struck or replaced: its index is left an unread variable, and the document refuses to save
status: closed
opened: 2026-12-22
priority: P1
cost: E
closed: 2026-12-24
pr: 10254
---


## Finding

Found by the UX lane building `crates/viewer/src/one_mate.rs`. Mate a
copy to an edge of member 2 of a pattern, then strike the mate in the
placement editor. The change is refused: "document … refused to save: persist: invalid
snapshot: an unnamed variable has no name and nothing reads it, and a
variable with no name is one something reads"
(`SnapshotError::AnonymousVarUnread`). Every change that takes such a mate
out of its bundle is refused the same way, a replacement included.

**Cause, from reading the code.** The mate's side is a pose, which reads a selection, which
reads the member by a typed index (`xs[2]`), each an unnamed variable.
`Doc::unread_anonymous_vars` (`crates/editor-core/src/doc.rs`) removes
them round by round over `Doc::definition_edges`, and that function
lists the reads of a defined variable, a pose, an index and a source, but
not of a selection (`VarDef::Select`). So the pose goes, the selection
goes, and the index the selection read stands with no reader. The
persist check then finds it.

## Fix

The sweep follows a selection's reads. `definition_edges` also orders
evaluation (`definition_order`), so either selections join it, or the
sweep reads the edges it needs apart; the second leaves the order as it
is. The kernel's edit doors (`door` in `crates/editor-core/src/edit.rs`)
run the sweep and not the check that refuses, so a recording hands out a
document no save takes; the viewer's bundle door runs that check itself
(`DocSession::bundle_judged`), so the editor holds the draft and says why.

`a_pattern_members_axis_and_plane_become_one_frame_mate`
(`crates/viewer/tests/one_mate.rs`) takes the offer there.

## Closed (2026-12-24)

PR 10254, by the fix that this row asks for: the counts and the releases come from one census, `read_sites`.
