Designer A, pane round 2

**I change to B, with one exception: while a tool is open, a selected node that failed still shows its status under the tool.** I drop the `Edit` button and the name/status lines for healthy nodes. I agree with the closed list, with one clarification under 1. Likely. All read from code, not run.

**1. Followed links: this is why the exception is needed.**
- For a healthy node, "nothing in the pane" is acceptable. The link still selects it, so the graph brings its box into view and marks it.
- For a failed node it is not. The status section is "the one place a failure is put into words" (`pane/status.rs`). The toolbar's failed badge, the graph's status glyph and the callouts' node links all lead there (G4, G6). With nothing drawn, the loud failed badge becomes a link that shows no words.
- This happens mid-mate: the Place tool commits live, so a mate can land and its run then fail with the tool still open. Reading why would mean closing the tool.
- So: with a tool open, the selected node's name (as plain text, no rename) and status are drawn exactly when its status is not an ordinary value (failed, downstream of a failure, or a requirement with no verdict). This depends only on the current state. The pane need not remember whether a link or a pick made the selection.
- Clarification to "no act is drawn": the offers inside a failure's status stay. They are part of that one status value and also appear on the viewport callout. An offer that leads to a value field closes the tool, like any other way into an editor.

**2. Does a name, status and button count as a second thing?** For a healthy node it is not a second editor, but it earns no place. Mid-mate nobody needs "HollowTube 1, ok": the tool's row already names the pick. The button was its only use, and 3 removes that. A failure is something to read, not a second thing being edited.

**3. Presses to reach the bend radius field**, having just picked the elbow as a seat:
- A: 1 (`Edit`).
- B, if closing the tool shows the selection: 1 (the tool's own close button). The elbow is still selected.
- B, if closing re-selects the node the tool edited: 2 (close, then click the elbow).

So with the right answer to 5, `Edit` duplicates the close button. That is the fact that changed my mind. If the last click was something else, both cost one more click. The hover naming what will be lost moves to the close button.

**4. Movement.** B is better: a pick on a healthy body changes nothing outside the tool's rows. The exception sits below the tool, so its arrival moves no tool row. It should be drawn as `pane::hold` blocks.

**5. On close.** I withdraw my round 1 rule (Place and re-pick return to the node they edited):
- **Commit:** the node it made, or for a re-pick the node it wrote.
- **Closed without a commit, Place included:** the selection as it stands, which is what was last clicked and is marked as selected. No extra rule, and it is what makes 3 cost one press.

This needs boolean, pattern, blend, projection and assertion to select what they make. `selects_what_it_makes` is false for them today, against the README's "A create gesture commits the node". B's report says creation commits already select what they made; for these five they do not.

**README paragraph** (replaces "The Properties pane is the inspector of the focus…" up to "What edits a node is one value"):

> The Properties pane edits one thing at a time, and it is plain which. A click has one reader: while a tool is open its clicks are the tool's picks, so they open no other editor. Today's means: what the pane edits is one derived value, the open tool if one is open and otherwise the selection, and the pane draws that alone. For a tool, that is its prompt, its picks and its controls. For a selected node, top to bottom: its name, renamed in place, its status and **Delete**; the acts that take it (**Extrude**, **Revolve**, **Add to the product**), enabled only while they would produce something and reading the same admission as the menu bar; its own values; then, folded, **Reads / read by** and **Display** (shown, the free-move probe). A failure can always be read: with a tool open, a selected node whose status is not an ordinary value has its name and status drawn under the tool, and nothing that edits it. Closing a tool leaves the pane on the selection, and a commit selects the node it made or wrote. An editor left while it holds an unfinished draft lets the draft go, and says so.

If "nothing that edits it" reads as excluding the failure's offers, add "beyond the offers its failure carries".

**For Ev:**
1. While a tool is open, does the pane show only the tool, plus the words of a failure when a failed node is selected?
2. Does leaving a tool drop its unfinished picks, and say so?

**If B holds at showing nothing at all**, B needs another place for a failure's words while a tool is open. I found none: the callout carries only the headline and offers, and only at a site the picture can draw.

Confidence: sure that links to a failure need somewhere to land; likely on the rest.
