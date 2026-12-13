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

**What the second fix pass closed.**
- The kernel no longer writes a tag as plain words: a node the
  speaker's document did not hold (`node <tag>`), a space with no name
  and no definer (`the space <id>`) and the read a name came through
  (`read <tag>`) are `Run::ByTag` runs, which `tree::said` and a drawn
  sentence say in words, the tag on hover.
- The held-picks lines (`seats::picks_line` and every tool's `line`)
  are sentences, drawn with their mentions (`create::picks_line_ui`), so
  two unlabelled nodes of one kind each hover their tag.
- `tree::Plain` bounds every viewer helper that writes what it is handed
  into plain text (`ToolKind::says`/`refuses`, `PanelRefusal`,
  `seats::open_pick`/`picks_line`, `placement::pick_lost`,
  `widgets::message_toned`/`message_link`, `app::toned`): a kernel
  `Sentence` does not satisfy it, and neither does the kernel's
  `impl From<Sentence> for String` reach them.
- An unnamed variable reads as its reader where the document is at
  hand (`props::variable_label`, VR2) and as "an unnamed variable"
  where not, its id on hover.

**What is left** (outside the inspector):
- The status line still spells tags in some news: "Fillet 01de99fcd6c1
  selects…", "free-moved in the space #18:…", "pick index: node
  0000…".
- **The scan's blind spot.** A sentence bound to a name and formatted by
  that name (`let s = Said(..).sentence(); format!("{s}")`) is not seen,
  and neither is a `Say` value whose own `Display` is the kernel's
  outside this crate. `tree::Plain` closes the helper doors, not
  `format!` itself.
