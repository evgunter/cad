**Branch:** `ux/ev-holes-checks`, which exists: it is PR 9153. Check it out and build on it. (The common brief says to start from `origin/main` and to open a PR. Here you do neither.) **Row (P1):** `work/ux/a-row-of-holes-lights-the-checks.md`, its `## Design (PR 9153)` section and build notes.

Ev approved both questions on 2026-12-22 ("yes to both!"). Read the PR's body and all its comments first. The text on the branch is approved: `crates/viewer/README.md` (the pick rule, and "A relation between two spaces is written only by a press whose control names it") and one sentence of `docs/DESIGN.md`. Change what it decides only by asking me. Correct a detail that the code shows to be wrong, and tell me.

**You build question 3 and what goes with it:**
1. **The Boolean tool's commit names what it writes.** Two operands in two spaces: "Place Extrude 2 into Extrude 1's space and subtract" for a body that nothing places; "Move Pattern 1 into Extrude 1's space and subtract" for a copy or a family. One press and one undo step. `session::in_one_space` places a lone body silently today, and that goes. `SessionOp::AddBoolean`, and `SessionOp::EachMember`'s subtract, carry the placements they write, so that the door refuses one that no control named.
2. **Where the press would leave something owed** (a constraint of the moved placement, or another reader, reads the space it leaves; or the operand is drawn away from where the model has it, by free-move), there is no such button. The panel says what is in the way and links to the placement's into row. Ask the action's own check, as the re-point offer does. Do not write a second judgement.
3. **More than two operands** in more than two spaces: every placement written is named. If that makes the button unreadable, show me what you propose.
4. **One selection rule at every seat that takes a family.** The exception at an intersection's member goes (`Seat::IntersectMember`, `Seat::reads_a_click_whole`).
5. **An empty result says why** on the operation's own status: "empty: its operands share no material", "empty: the tool removes all of it". It is not a finding and not a failure. An empty product is said on the toolbar's `product:` entry, which PR 9272 is adding: if that has not landed when you get there, do the rest and tell me.
6. The doc on `SessionOp::AddBoolean` that says a copy placed by values is re-targeted in place is stale.

4 and 5 land in the same commit. Without 5, a row intersected whole is an empty body that nobody is told about.

**Not yours:** the piece-count finding and its one-press assertion (question 2). `ux/connectedness` builds it. The DESIGN sentence stays on your branch.

**Red first, through the app:** the plate and the pin from two free profiles. Subtract the pin; subtract a pattern of four pins; subtract a placed copy; subtract a copy that a mate holds. For each, assert the button's words, what the document holds after one press, and that one undo restores it.

**Other lanes near you:** `ux/into-the-world` and `ux/spaces-said` both touch how a space is said. Use the one function they settle on for the words, and merge main when either lands.

When you report, give me the claims a reviewer should try to break. I rewrite the PR's body from your report, so do not edit it.
