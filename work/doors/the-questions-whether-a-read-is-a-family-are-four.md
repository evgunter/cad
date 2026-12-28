---
id: the-questions-whether-a-read-is-a-family-are-four
kind: issue
title: "Whether a read is a family is asked in five places in the viewer, and nothing holds them equal"
status: open
opened: 2026-12-25
priority: P3
cost: E
---

From the style half of PR 11186's review (lines at `4fdab49221`).

- `repeatable`, `several_bodies`, `require_placeable` and `family_binder`
  (`crates/viewer/src/session.rs`) each ask whether a read is a family, two by
  `admits_read(.., Instances)` and two by the binder; `lists::is_a_family` is a
  fifth.
- `lists_keep_their_entries::halves_and_cut_copies_taken_out_of_a_group_come_back`
  says that each press brings "that one and no other" and checks volumes, which
  are equal for all the halves. It does not check where the bodies stand either.
- `KeyBinder`'s doc still says "what a pattern of a pattern repeats in".
- A refused `Place` of a family says to unite it, and not that one member can be
  placed.
