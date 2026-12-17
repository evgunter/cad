# Review brief: PR 9552 (lens exits: plane_side's Undecided split, not refused)

Read review-common.md first. PR: https://github.com/evgunter/cad/pull/9552, head 1da5a43bd2. Read its body and comments. Also read the row work/embedchart/exits-behind-the-lens-once-its-pencil-reads-it.md on the branch.

## What to check
1. **Soundness.** `plane_side` now returns Result<Sign, Unsided{Shape, Undecided}>. The pencil answers Smaller when a side is Undecided and the cell is `wide`. Confirm:
   - a split never yields Embedded on its own;
   - Undecided is only returned where a smaller cell can narrow the answer;
   - Shape is still returned (refusing) where no smaller cell can help.
   Is any previous caller of plane_side's old return now reading Undecided as a sign?
2. **Termination.** With `wide` guarding, can a cell that stays Undecided recurse without bound? What stops it: a depth floor, or a budget?
3. **"After trying both orders."** Check that both orders are actually tried, and that the result doesn't depend on the order.
4. **Mutants.** Re-run (1) and (2), which should go red. For (3), check the claim that dropping `wide` is cost-only.
5. **Trace.** Check the A–E classification against the code where you can. In particular: are D/E's Crosses (coincident valence-2 vertices at a node, with no shared vertex) true self-touches, or a false verdict? If they're false, that's a finding (a new row), not a blocker for this PR.
6. **Witness.** It's in the slow set and runs in about 13 s. Is it red on main?
7. **Rules.** No trailer; no identifiers; no other program's work/ edits; census pins honest; the docs match the code.

Report your findings to @parent, each with file:line and severity (blocker / should-fix / nit). Don't push to the PR branch, and don't comment on GitHub.
