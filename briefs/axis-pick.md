# ux/axis-pick: click the straight side to revolve about it

Read `briefs/lane-common.md` first. Branch: `ux/axis-pick`, made from `origin/ux/axis-line` (the document half, not landed yet), not from main; merge that branch as it moves. One row: `work/ux/the-revolve-axis-is-not-drawn.md` (P1). Its "Design" section is settled; build the viewer's half of it. `briefs/axis-line.md` is the other half, and that lane (`git log origin/ux/axis-line`) owns `editor-core`, `pncad` and `pncad-py`: ask it for a door, do not write one there.

**The doors that the other half gives you**: `SessionOp::AddRevolve { profile, axis: Pose2Def<Formula>, angle }`; `Pose2Def::along(piece)` and `Pose2Def::moved(SketchAxis, [x, y], spin)`; a picked edge gives its piece by `ProfileEdgeRef::drawn()`; `Doc::axis_line(node)` reads a revolve's line; `DocEdit::SetParam` at `SlotId::Operand(OperandSlot::AxisLine)` re-points it; refusals are `EditError::AxisLine { node, fault: LineFault }`. A revolve may turn about a line of its own profile, or of another profile drawn on the same frame. That lane keeps the viewer compiling with the form as it was; what the form becomes is yours, so tell it before you both write in `pane/create.rs`.

## What a person asked for

"it is currently pretty hard to make a sphere … you can't (as far as i can tell) select the axis to rotate around by just clicking the straight part of the semicircle, and instead have to figure out where it is."

So the test of this unit is that person's walk, driven in the real app: draw a half disc, press Revolve, click its straight side, and there is a sphere. No number is read or typed.

## What I want, in this order

1. **Revolve opens a pick.** With a profile selected, its lines are drawn as candidates: its straight pieces, and its x and y axes. A hover lights the one that a click would take, and says it ("along step 4 of Profile 1", in the words that the app already has for a piece). The click makes the revolve with a full turn, as one undo step. Escape leaves nothing behind. No default axis, and no number written.
2. **Where the click cannot work, it says why before it is pressed**, as other tools do: a line that the profile crosses (a circle's own diameter, a side with the outline on both sides of it), an arc. If the crossing is only known by trying, say how you find it, and what it costs.
3. **Re-pointing**: a revolve that exists has an axis row in Properties, "axis: along step 4 of Profile 1", with the same pick behind it, and **Flip**. A revolve made before this, about a moved axis, keeps its slides and its spin as rows.
4. The picture shows the axis in use as it does today, for both forms.

**New axis line**, the lead from a 3-D datum to **Draw on…**, and re-seating a profile stay on the row; do not build them here. Say in the report whether anything about them became easier or harder.

## Beware of

- One pick machinery: use the seats and roles that the Combine tools and the re-pick tool have (`seats.rs`, `combine.rs`, `tools.rs`). `ux/easy-picks` (PR 10254) adds a path as a kind of its own there and is under review; read it, and do as it does.
- `ux/outline-held` (PR 10160) changes the profile editor. A profile whose outline is unfinished has no revolve, and the button says so.
- What is lit and what is drawn over what is one order in one place (`DRAW_ORDER`).
- Nothing moves under a resting pointer.
- Look at every state in a picture at 1280×800, `deviceScaleFactor` 2: candidates, hover, a refused line, the result.
