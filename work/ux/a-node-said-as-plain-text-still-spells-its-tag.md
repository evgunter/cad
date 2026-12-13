---
id: a-node-said-as-plain-text-still-spells-its-tag
kind: issue
title: a node said as plain text (refusal hovers, space names, part-node picks) still spells its tag, and two same-kind nodes in a plain line read alike
status: open
opened: 2026-12-13
priority: P2
cost: M
---


## Finding

Found by `ux/inspector` (rows `node-names-carry-their-digest`) while
moving the viewer to GUI-DESIGN G4 (a node is named by its label, or its
kind, never its tag; the hover gives the tag). Drawn sentences now follow
it (`widgets::sentence_drawn` spells a mention by `tree::spelled` and
hovers `tree::node_hover`), and the plain-text lines the sweep reached go
through `tree::said`. What is left still reaches the screen through the
kernel's `Display` (`Speaker::TAG`):

- `crate::shown` (`crates/viewer/src/lib.rs`, `shown`): a refusal as a
  `String`, drawn on disabled-control hovers (the range door, the unit
  door, the Delete refusal, `widgets::gated_button` callers). Every
  `display_said(self, Speaker::TAG, f)` impl it ends in (`seats.rs`,
  `idpass.rs`, `pickindex.rs`, `shelltool.rs`, `placement.rs`,
  `session/refuse.rs` `Refusal`'s `Display`) spells a node with its tag.
- `display.rs` (`AdmissionFault`'s `Display`, the space arms near
  `Said(&space, Speaker::TAG)`): "free-move moves Space 7a2600f6373e".
- `placement.rs` (`PlacementEditor::line`, near `Said(pick, by).sentence()`):
  a part's node the assembly does not hold reads "the end cap of node
  3e905d8015dc"; the speaker has nothing to name it by.

And one consequence of the ruling for lines that are plain text: a seated
tool's held-picks line (`seats::seat_line`), the mirror's plane line and
the placement editor's row say two unlabelled nodes of one kind alike
("member 1: Extrude; member 2: Extrude", two copies "on Place"), with no
hover to tell them apart. Drawing those lines as sentences (mentions, so
the hover gives each node's tag) is the fix the ruling points at.

## Seen again (ux/mate-picks, PR 9155)

A landed mate's row now says its seats as written through the same
door (`placement::SeatReads::said`, through `tree::said`), so it reads
as the picks did. That includes the collision: in
`mate_kinds::a_landed_frame_mate_says_each_seat_and_each_side`, the
`on` and `to` of a frame between post_b's copy and post_a's copy read
word for word alike (`…, on InstantiatePart`). The test therefore
tells the two copies apart by what each seat holds, not by the line.
