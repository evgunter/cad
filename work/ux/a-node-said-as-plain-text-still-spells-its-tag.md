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
- `tree::Plain` bounds the viewer helpers that write what they are
  handed into plain text (`ToolKind::says`/`refuses`, `PanelRefusal`,
  `seats::open_pick`/`picks_line`, `placement::pick_lost`,
  `widgets::message_toned`/`message_link`, `app::toned`), so a kernel
  `Sentence` passed to one directly does not compile. It is a hint, not
  a door: `String::from`, `.into()`, `.to_string()`, `format!` and
  `format_args!` all still turn a sentence into the kernel's spelling,
  and `frame::Message::new` and `Offer::commit` take a `String` outside
  the bound.
- An unnamed variable reads as its reader where the document is at
  hand (`props::variable_label`, VR2) and as "an unnamed variable"
  where not, its id on hover.

**What the third fix pass closed.**
- **The class door is a check, not a list**: every frame the app
  harness paints (`app::drive::painted`, under `Driven` and `Driver`)
  fails when a run outside a tooltip spells a node's tag or a
  variable's or space's id (`drive::tags_in_plain_view`), so every
  driven test is a probe. `drive::KNOWN_TAG_SITES` is where a site it
  cannot yet hold would be listed, by its row; it is empty.
- What it found, now words: the placement editor's value fields while
  a change lands (`placement::value_text`), the taken-name refusal
  (`ByTag::Aside`), the status line's maintenance notices (a
  sentence, not `row.to_string()`), and a name's profile step
  (`ByTag::Step`). Fixed without a probe reaching them: the check
  finding's offer buttons (`recourse.rs`), a driven field's formula
  reading an undeclared or unnamed variable (`props::Definition::of`),
  `EvalError` (a `Say` value now, its variables mentions),
  `Speaker::output` and `Speaker::space` with no document.

**What is left** (outside what any probe reaches):
- A sentence flattened by the kernel's spelling (`format!("{s}")`,
  `.to_string()`, `String::from`) on a surface no driven test paints
  still shows its tags; the painted-run check finds it the day a test
  paints it. The scan (`tree::plain_text_tests`) catches the
  spellings it names in source, not a sentence bound to a name first.
- `refactor.rs` writes a profile step's tag as words in its own
  refusals (`profile step {step}`); no viewer surface paints them yet.
- **A sentence with no document at hand says a placement by its kind**
  ("Place") and not by what it copies ("the copy of Extrude 1"). PR 9818
  gave the name to every surface that speaks a node over a document
  (`tree::called`, `tree::said_in`, `widgets::sentence`). A mention
  spoken by `Speaker::TAG` has nothing to read the copied body from, so
  `Refusal`'s and `EditError`'s `Display`, and what is built from them,
  still say the kind. The viewer README's *Not yet* under "Where a body
  stands is said one way" links here.
