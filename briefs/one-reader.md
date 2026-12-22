**Branch:** `ux/one-reader`. **Rows, in this order, one commit series each:**
1. (P1) `work/ux/the-profile-on-a-face-form-and-a-tool-read-one-click-together.md`
2. (P1) `work/ux/five-creations-leave-the-selection-on-what-they-read.md`

Both rows are on `origin/ux/orchestrator`, not yet on main: take them with `git checkout origin/ux/orchestrator -- <the two paths>`.

Neither waits on an answer from Ev. PR 9782 asks Ev whether the Properties pane should show only the open tool. Read its body and its README paragraph so that your work fits under a yes, but do not build that question here: the selected node's rows stay under the tool, as today.

**Row 1.**
- Reproduce both halves through the app first: the form open beside a tool with one face click reaching both, and a held placement change lost in silence when another tool opens.
- The form becomes a `ToolKind`. Every match over the kinds then has an arm for it: `pick_kinds`, `commits`, `survive`, `feed`, `ALL`. Look for what read `Drafts::on_face_open` and make it read the open tool. No flag stays behind.
- "Draw on…" can open the form from a profile that holds an unfinished draft. The draft goes by the one leaving rule, and it is said. Losing it is the worst case of this rule, so test that one.
- One leaving rule, in one place, for every way an editor closes: its own button, another tool opening, `edit placement` on another node, a finding's lead, and a document that is replaced. Sweep the doors and list them.
- The way out of the Place tool reads **Close**. Say on hover what goes, when something is held. Check the other tools' word: **Cancel** is right where nothing has landed.

**Row 2.**
- The rule is the README's: a create gesture selects the node its noun names. Derive the test's list from the operations and not by hand.
- Check that a blend's size takes the cursor after **Commit blend**, through the app.
- An operation that a finding's button runs is not a create gesture, and keeps the selection.
- Read what a Boolean, a pattern and an assertion do next. If selecting the new node makes some other flow worse, say so to me with the case before you choose.
