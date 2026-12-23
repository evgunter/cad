# `ux/open-on-the-selection`: a tool opens on what is selected, and a commit shows what it made

**Rows, in this order, one commit series each:**
1. (P1) `work/ux/extrude-on-a-face-makes-a-separate-body.md`
2. (P2) `work/ux/a-tool-explains-its-semantics-instead-of-its-steps.md`
3. (P2) `work/ux/remove-loop-keeps-the-keyboard.md`

**Two bodies is the design, and stays.** Nothing here changes what an extrude makes, and no join by default is on the table.

**Check first what is already true on main.** The rows were driven on 12-11 and 12-13. Since then 9815 made every create gesture select the node its noun names, 9782 made the open tool take the Properties pane alone, 9818 names a body by where it stands, and 9783 changed how a mated group is added. Drive row 1's steps on today's main and tell me in your PR body which of its four fixes were still owed.

**Row 1.**
- **One rule, for every tool that takes picks:** a tool opened with something selected that it takes has it as its first pick. Derive the tools from `ToolKind::ALL` and what each one picks, and not from a list. The seed goes through the same door as a click (`Tools::feed` and each tool's own `feed`), so that a pick it would refuse is refused the same way, and one it would read as another thing (a face for its body) is read the same way.
- A tool with nothing it takes selected opens as today, and says what to pick.
- **What a seed is not:** work a person did. Opening a tool and closing it again must not say that picks were lost (`Tools::leaving_loses`, `OpenTool::leaving_loses`). Decide where that is known, and say it in one place.
- Read what else opens a tool: a finding's button, the re-pick form, `edit placement`, the boolean tool waiting behind the placement editor (`Tools::open`), and "New profile on a face…", which opens on what it was last drawn on. Each keeps the pick it was opened for.
- **The second pick.** With an extrude selected whose profile stands on another body's face, the Boolean tool also offers that body as the second pick. Offered, so one press takes it, and nothing is taken in silence. Read off the document which body it is; where the two stand in different spaces the button's words already say what will be placed or moved.
- **After a commit** the node it made is selected in the Properties pane, in the graph strip and in the picture. In the strip that means in view: today a new node can land outside it. Bring it into view without moving anything under a resting pointer (`pane/hold.rs`, and `the-graph-refits-its-camera-when-its-canvas-resizes`, P3, whose ground this touches). The strip's shrinking to unreadable is its own row; leave it.
- **Focus.** After a commit the keyboard is on `Pattern tool…`, which nobody reached for. Find why. I expect the focused button goes with the tool's form and egui hands the focus to whatever has its place, and that row 3 is the same defect. If so, fix it once.

**Row 2.** The README's "A create gesture commits the node" (Ev, 2026-11-01) says that no create form holds a value, so the row's **radius field in the form is out**: the committed blend is selected and its size takes the cursor (9815). What is left is the words and the graph: one line saying the steps, the freeze note where a person who wants it finds it (the shell tool has its twin), and a body selected in the graph is a body to `Select all edges`. The last is likely row 1's rule already.

**Row 3.** A selection change leaves no focus on a button that the person did not reach for. The variables list's row focus must keep working; the row says why the obvious fix breaks it.
