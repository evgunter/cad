---
id: the-transform-tool-and-the-placement-editor-are-one-editor-under-two-names
kind: issue
title: viewer: the transform tool and editing a placement are the same editor under two tool names, and nothing says so
status: closed
opened: 2026-11-22
priority: P1
cost: M
closed: 2026-12-04
branch: doors/place-tool
pr: 8219
---

**Ev reported this** (in chat, 2026-11-22): "unclear what the relation between the 'transform tool' and editing a placement is".

They are the same editor. `ToolKind::Transform` (`crates/viewer/src/tools.rs:67-69`, labelled "transform" at `:107`) hands a pick to `MateTool::moving` / `moving_picked` (`tools.rs:948-960`). That replaces the open tool with `OpenTool::Mate`, the placement editor (`crates/viewer/src/matetool.rs:1829-1846`, `door_on(..., Purpose::Moving)` at `:1348`, `:1375`). `TransformTool` itself (`crates/viewer/src/combine.rs:1115-1125`) holds only the which-half-of-a-split wait. The mate tool opens the same editor (`crates/viewer/src/pane/create.rs:642-645`, "pick a body to place it, or a copy to edit its placement"), as do a tree row and a constraint row (`matetool.rs:1-15`). The transform panel says only "pick the body or the copy to move" (`create.rs:1474-1490`).

So there are three or four doors into one editor, under two tool names, and the person is never told they lead to the same place. The fork is whether to keep two tools (a transform door that opens the placement editor and says so in its panel) or to fold them into one named tool. That is why `design: true` is set. Related: `work/doors/a-pick-opening-the-edit-door-starts-a-mate-row.md` (open).

## The question

**Premise, corrected.** It is one editor (`MateTool`) with two palette doors whose opening rules have drifted apart in four places:
1. A viewport pick on a copy: the mate tool opens the editor and starts a mate row with the picked face in its `on` seat; Transform starts no row.
2. A tree pick with nothing open: Transform opens the editor; the mate tool does nothing and says nothing (`Tools::feed`, `pick_datum`).
3. A split picked whole: Transform asks which half; the mate tool only says the half is unchosen.
4. A pattern's family: Transform refuses it ("edit the pattern"); the mate tool and the tree open it. The viewer README says that editor is where a pattern's spacing and step are edited (its slide and spin rows), so the refusal points at the editor it refused to open.

Both palette names are older than the editor: "mate tool" dates from when it committed one mate (before PR 6300), "Transform" from when it wrote its own node (before PR 6356). Ev's ruling on PR 6281 retired Transform into the placement editor and rejected a second editor of one bundle. Keeping `ToolKind::Transform` as a button was an implementer's reading in PR 6356, and the viewer README sentences describing it (`ca2ada7815`, `2cde085b7d`) are agent-written.

**Agreed by both designers (likely):**
- One palette tool, named for what it edits ("Placement tool…"). `ToolKind::Transform`, `TransformTool`, `OpenTool::Transform` and `Purpose::Moving` go. The editor holds the split-half wait itself.
- One opening rule at every door: a tree pick opens the editor; a split asks for its half; a pattern member opens the pattern's placement from every door, and the panel names it as the pattern ("editing the pattern X: 4 members, its values read `k`").
- No row is focused when the editor opens on a bundle; a pick with no row focused starts a new row, and re-seating a loaded mate means clicking its row first. (This also fixes today's silent re-seat of loaded mate 0.)
- A *new* row with an empty seat is marked "incomplete: not part of the placement yet" and is left out of what is committed, so a typed value commits at once. A *loaded* mate whose pick was lost still holds the draft, as today, since leaving it out would delete it silently.
- The code names follow (`MateTool` → `PlacementEditor`, `ToolKind::Mate` → `ToolKind::Placement`), so "mate" names a row, not the tool.

**For Ev to rule:**
1. **The opening pick on a copy.** Does the face it names seed a new mate row's `on` seat (mating a copy cold takes two picks; someone who only wants to type a value sees one incomplete row), or does it only choose the placement (three picks to mate cold; no row appears unasked)? The designers did not converge: each moved to the other's position in successive rounds. The question beneath it is whether that first click is a deliberate choice of a face, or only of which copy to edit.
2. **The name**: "Placement tool…" (matches the tree's `edit placement` and the panel) or "Place…" (matches the gesture on an unplaced body; reads oddly on a placed copy).

This settles `a-pick-opening-the-edit-door-starts-a-mate-row` too (its question is ruling 1 here).

## Decided (Ev, PR 8205, 2026-12-04)

1. **The opening pick only chooses the placement** ("i think just the placement?"). It seats nothing, from every door. With no row focused, a pick on the copy starts a new mate row, so mating a copy cold from the viewport takes three picks.
2. **The tool is named "Place"** (the palette entry "Place…").

Everything the designers agreed is built as stated in `## The question`: one tool; one opening rule; a pattern member opens the pattern's placement from every door, and the panel names it as the pattern; a new row with an empty seat is marked incomplete and left out of the commit; a loaded mate whose pick was lost still holds the draft; no row is focused on load. The code names follow the tool's name. Ev added that choices like these are easy to change later and visible to the person using the tool, so an orchestrator may pick and continue on such cases rather than ask.

## Closed

Built on `doors/place-tool`. One palette tool, `Place…` (`ToolKind::Place`, `OpenTool::Place`); `MateTool` is `PlacementEditor`, `MateToolError` `PlacementError`, `MateToolEvent` `PlacementEvent` (the module is `crates/viewer/src/placement.rs`, renamed from `matetool.rs` in the review fix pass, and its tests `tests/placement_editor.rs`). `ToolKind::Transform`, `TransformTool`, `OpenTool::Transform`, `Purpose::Moving`, `PlacementEditor::moving`/`moving_picked` and the `PatternFamily`/`HalfUnchosen` events are gone. `door_on` is the one opening rule for the picture and the tree (`PlacementEditor::pick`, `PlacementEditor::pick_node`); the editor holds the split-half wait itself (`awaiting_half`, `choose_half`, `Tools::place_half`). The opening pick seats nothing; `PlaceDraft::active` is an `Option`, `None` on every load; a pick with none focused starts a row. A new row with an empty seat is incomplete (`PlacementEditor::incomplete`), marked in the panel, left out of the bundle, and kept across a landing; a loaded row never is. The panel's prompt is `PlacementEditor::prompt`, which names a pattern's placement as the pattern from every door.
