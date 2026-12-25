---
id: a-half-that-a-feature-uses-does-not-keep-the-patterns-entry
kind: issue
title: A half that a feature uses does not keep the pattern's entry when the other halves are taken out by hand
status: open
opened: 2026-12-25
priority: P2
cost: E
---

Found by the second look at PR 11027 (m3, probe `p4` in `mod second_look_11027`, `crates/viewer/tests/lists_keep_their_entries.rs` on `doors/one-member-of-a-listed-family-review-2`).

Split each member of a pattern, list both halves of all of them, and unite one half of member 0 with another body. Take that half of each other member out by hand. The entry of those halves goes with the last one, though the union still uses half 0, so its result stands for that one. The ruling is that the entry stays while a feature still uses one of its members, and it does so for a pattern that is not split.

**Cause.** `takers` (`crates/viewer/src/group.rs`) answers "the whole" for a feature that reads a half of one member, and `members_taken` counts only what is taken alone. An add of the halves then does not leave out the one in use either.

PR 11039 changes how a half of a member is addressed, and rewrites this code. The cure goes on top of it: `takers` answers the members whose half is read.

**Done when** the entry stays in that case, an add of the halves leaves out the one in use, and a row does both.
