# Review: a thread's size as a value of the document (evgunter/cad PR 12432)

You are the one reviewer of this unit. The project is a Rust B-rep CAD kernel
with a document, Python and a viewer over it. **Frozen head:
`5d652b3520dc96e7479e2ca8afa942639f507a48`** on `newverbs/thread-by-size`;
review that commit and nothing later. The PR that it was stacked on, 11897, is
on main now, so the unit is `git diff 5a83828b1ba..5d652b3520d`. A defect that
is only main's is a NOTE. The unit's row is
`work/newverbs/a-thread-is-written-by-its-standard-size.md`, of which this is
part 1, and the design is `docs/DESIGN.md` `[variables.threads]` with the
clauses on variables round it, and `crates/editor-core/VARIABLES.md`. A FULL
review. You review and report, and change nothing in the unit.

**Read first, in full:** `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md`
(the second half of your review), `memories/review-and-dependency-policy.md`
and `memories/agent-lane-operations.md`. Then the PR's body and its comments
(`gh api repos/evgunter/cad/pulls/12432`, `.../issues/12432/comments`,
`.../pulls/12432/comments`; only `gh api` works here).

## Where to work

This session's own checkout, detached at the frozen head (fetch branches by
name, never everything). Heavy cargo work takes a slot
(`local-scripts/with-build-slot.sh`), `CARGO_INCREMENTAL=0` and
`CARGO_BUILD_JOBS=2`: a release build of this tree ran out of memory on a
machine like yours. Throwaway probes go on a branch of your own,
`newverbs/review-size-<six random letters>-probes`, pushed often, since this
machine can go away, and never merged. That is your permission to push there.
Read `git status` before each commit: no build output in it. Push nothing to
the unit's branch and post nothing on GitHub. Your commits carry no
Co-Authored-By or session trailer, and nothing that you write says which model
you are.

## Claims to falsify

Run things. A claim that you broke with a probe, a mutant or a measured wrong
value counts as DEMONSTRATED; say which it is.

1. **The shipped numbers are right**: every diameter and pitch of the ISO
   metric coarse series from M1.6 to M24, against what you know and against
   any source that you can reach, and the source that the table names is
   described truly. Is a size of the first-choice series missing?
2. **The table's numbers stand once in a document.** After any edit, a save
   and a load, no length that the table gives is stored a second time, and a
   written length keeps its unit.
3. **A name that the table does not have refuses in the run, by name, with a
   way through that works**, wherever a size is read: a slot, another
   variable, a claim, a count, Python, the viewer. Rename and remove rows,
   delete and rename the table and the size, point a size at a variable that
   is no table, make a cycle.
4. **An edit rebuilds the nodes that read a length which changed, and what is
   built from them, and no others.** Find an edit that rebuilds too little,
   which would be a stale body, before one that rebuilds too much.
5. **Every pass over variables knows the two new kinds**: rename, delete,
   copy of a part, a document read by another, undo, groups and repetition,
   the dimension of a formula, duals and intervals, a Monte-Carlo run. Look
   for a `match` or a list that fell through to a default.
6. **A file with these values loads to the same document, and a file that is
   wrong refuses typed**: two rows of one name, a length that is zero,
   negative, infinite or in no unit, a name with odd characters, no name for
   the table, and a file from before this change.
7. **The change of a refusal's field from a `Dimension` to a `VarKind`** says
   no less than it did, in the Rust API, in Python's tags and in the viewer.
8. **The nearest names offered are sensible**, and never a wrong thread
   offered as if it were the one asked for: M6x0.75, m6, `M 6`, "1/4-20", a
   name of digits that overflow.
9. **The structure will bear part 2 and what follows**: one call that cuts a
   thread from a size, a table that another document holds, a tolerance class
   or a clearance with its source, a second standard. What would have to be
   taken out again? Is a table held in the same way as the font that
   `[variables.text]` describes?
10. **The tests can fail.** Mutate the lookup, the key, the checks on load and
    the refusals, and name each mutant that survives.
11. **The guide, the stub and the docs say what is true**, the example run.

Known to the dispatcher: the whole of `editor-core` has not run on this head,
and the hosted gate has not run. The viewer cannot edit either kind, which is
on a row.

These are the dispatcher's beliefs, and any of them can be wrong, the framing
included. Correcting the dispatcher is a finding.

## The report

Push it as `REPORT.md` on your probes branch, and send it, whole, to the
session that started you as your final message. Then stop: leave nothing
running.

- Verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT.
- Findings as MAJOR, MINOR, NOTE, each with `file:line`, what goes wrong for
  whom, a pose or input that shows it, and DEMONSTRATED or BY-INSPECTION.
- Each claim above: held, broken or not reached, with the evidence in a line.
- Deviations from the design or the row: disclosed, or SILENT.
- Three scores from 1 to 5, each with a line of evidence: idiom and structure;
  test quality (do the tests pin the real contract?); honesty of docs and
  comments.
- `## Style`, as the style page asks, with the questions that you exercised.
- What you ran, with counts, and what you did not run.
- When you started and when you reported (UTC), and time lost to a queue.
