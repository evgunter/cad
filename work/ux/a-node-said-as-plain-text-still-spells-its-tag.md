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

Found by `ux/inspector` (rows `node-names-carry-their-digest`) moving the
viewer to GUI-DESIGN G4 (a node is named by its label, or its kind, never
its tag; its hover gives the tag), and narrowed by that PR's fix pass.

**What the fix pass closed.** The viewer writes a sentence as plain text
through one door, `tree::said` (and `tree::display_said`, which every
viewer `Display` over a `Say` value now is).
`tree::plain_text_tests::no_production_code_spells_a_sentence_by_the_kernels_door`
refuses the kernel's spellings in production source:
- `document::display_said(`;
- `.sentence().to_string()` and `sentence!(…).to_string()`;
- a `sentence!(…)` or `.sentence()` handed to `format!`, `format_args!`,
  `write!` or `writeln!` outside a `said(&…)`.

The sites the reviews counted are all through it now:
- the 20 `display_said(.., Speaker::TAG, ..)` impls;
- `display.rs`'s space arms;
- `placement.rs` `said_target`;
- `create.rs` (strike / into / a datum in / edges picked);
- `frame.rs:1576`;
- `pane/view.rs` `space_label`;
- `world.rs:1608`;
- `combine.rs` (×6);
- `seats.rs:685`;
- `drafts.rs:2570`;
- `recourse.rs` (×2);
- `scene.rs`;
- `shelltool.rs`;
- `idpass.rs`;
- `relations.rs`;
- `session/refuse.rs` (`Refusal`'s `Display`, `render`, `undeclared_wording`).

**What is left:**
- **The scan's blind spot.** A sentence bound to a name and formatted by
  that name (`let s = Said(..).sentence(); format!("{s}")`) is not seen,
  and neither is a `Say` value whose own `Display` is the kernel's
  outside this crate. A typed plain-text value (a newtype the formatting
  macros cannot take a `Sentence` into) would close it.
- **Plain lines cannot hover.** A seated tool's held-picks line
  (`seats::seat_line`), the mirror's plane line and the placement
  editor's row say two unlabelled nodes of one kind alike ("member 1:
  Extrude; member 2: Extrude", two copies "on Place"). A node the
  speaker cannot name reads `node`. Drawing those lines as sentences
  (mentions, so each name's hover gives its tag) is the fix the ruling
  points at.

## Seen again (ux/mate-picks, PR 9155)

A landed mate's row now says its seats as written through the same
door (`placement::SeatReads::said`, through `tree::said`), so it reads
as the picks did. That includes the collision: in
`mate_kinds::a_landed_frame_mate_says_each_seat_and_each_side`, the
`on` and `to` of a frame between post_b's copy and post_a's copy read
word for word alike (`…, on InstantiatePart`). The test therefore
tells the two copies apart by what each seat holds, not by the line.
