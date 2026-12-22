Designer B, pane round 2

**I change to A: the selection's name, its status and one `Edit <node>` door are drawn under the open tool.** I agree plainly; the closed list stands as you wrote it.

The fact that moves me, stated without the question: G6 gives a failure's whole text exactly one home, "the node's properties draw it whole, which a click on the box's status opens (G4)"; the viewport draws only its headline. A followed link and a status click are explicit asks to see a node, and they are how a person finds out why the mate they just landed made something fail. Under my round-1 answer both do nothing visible while a tool is open, and the whole failure has nowhere to be read without dropping the tool's draft. I had noticed the dead link in round 1 and accepted it; that was wrong, because I had not counted that the text has no other home.

On your five:
1. **Followed link, tool open.** Under "nothing" it is dead, which is not acceptable (above). The other fixes are worse: a link that closes the tool drops a draft on a stray click, and greying links hides the failure. So the name and status are drawn.
2. **Is it a second thing?** No. Ev's words were "open for editing"; a name that is not a rename field, a status, and a door edit nothing. Mid-mate it is used for two things: reading what a landed mate did to a node (ok, failed, poisoned and why), and leaving for that node in one press with the loss said first.
3. **Presses to "change this body's bend radius".** A: one (`Edit HollowTube 1`) when the body is the last pick; two when it is not (its link in a mate row, then `Edit`). Nothing drawn: always two (close, click the body), and the loss is said only afterwards. A is never more presses and says the loss before.
4. **Movement.** A's lines sit below every tool row and change only on a pick or a link, when the pointer is in the picture, the graph or on the link pressed; no tool row moves. So it is churn, not a `pane::hold` hazard. I do not make "name and status only after a followed link, not after a pick" a rule: the pane would have to store how the selection was made, which is a second value kept in step by hand.
5. **On close.** As A, and as I had it: the node the tool made; for Place and re-pick the node it was editing; otherwise the selection. This depends on A's off-question finding that several creations do not select what they make (`SessionOp::selects_what_it_makes`), which should be filed and fixed with it.

Two points I hold inside A's shape, for the orchestrator to settle rather than Ev:
- **The status is drawn as the one failure value, offers included** (G6: "Every surface that shows it draws that value, never words of its own"). Its offers are the failure's, not the selection's acts, so the closed "no act of the selection" line does not remove them. An offer that opens another editor (a lead into the placement editor or the assertion tool) leaves the open tool by the one leaving rule, said.
- **`Edit` is absent, not greyed, where the selection is what the tool already edits, and where the node has no edit surface** (`EditSurface::Nothing`): a door to nothing is not a door.

README paragraph ("Using it"), principle first, then today's means:

> **The Properties pane edits one thing at a time.** A click in the picture or the graph has one reader. While a tool is open the tool reads it, and the tool is the one thing the pane edits; with no tool open the selection is. What the pane edits is one value, derived from the open tool and the selection and never stored, and the pane draws by matching on it, so two editors have nowhere to be drawn.
>
> Today that is met as follows. With a tool open the pane draws the tool (its prompt, its picks, its controls and its way out). Under it the selection is named, as a link and not a rename field, with its status and one door, **Edit** *node*, which closes the tool and opens that node's editor; the door's hover says what the tool would lose. Nothing else of the selection is drawn: no value, no act, no **Delete**. A pick, a graph click included, never closes a tool; a followed link moves the selection and seats nothing, so the status it leads to is read under the tool. Leaving an editor that holds an unfinished draft lets the draft go and says so, by one rule for every editor. When a tool closes, the pane shows the node it made, or the node it was editing, or else the selection.
>
> With no tool open the pane draws the selected node, top to bottom: its name, renamed in place, its status and **Delete**; the acts that take it (**Extrude**, **Revolve**, **Add to the product**), enabled only while they would produce something and reading the same admission as the menu bar; the node's own values; then, folded, **Reads / read by** and **Display**. What edits a node is one value, `EditSurface` (...as now).

Confidence: likely on A's shape (up from my round-1 "likely" on nothing, on the G6 fact). Sure that neither shape is a second thing "open for editing". Nothing built or run; no `analysis/` branch read.
