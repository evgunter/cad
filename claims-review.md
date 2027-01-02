# Review: a document claims release and least draft (evgunter/cad PR 12418)

You are the one reviewer of this unit. The project is a Rust B-rep CAD kernel
with a document, Python and a viewer over it. **Frozen head:
`e06df24a1ca`** on `newverbs/release-claims`; review that commit and nothing
later. It has main at `5dfb782c3d8` merged in: the unit is
`git diff 5dfb782c3d8..e06df24a1ca`. A defect that is only main's is a NOTE.
The unit's row is `a-document-claims-release-and-least-draft` under `work/`,
and the design is `docs/DRAFT-DESIGN.md` DR6, `docs/DESIGN.md` `[assertions]`
and `crates/viewer/GUI-DESIGN.md`. A FULL review. You review and report, and
change nothing in the unit.

**Read first, in full:** `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md`
(the second half of your review), `memories/review-and-dependency-policy.md`
and `memories/agent-lane-operations.md`. Then the PR's body and its comments
(`gh api repos/evgunter/cad/pulls/12418`, `.../issues/12418/comments`,
`.../pulls/12418/comments`; only `gh api` works here). Pictures are on the
branch `newverbs/release-claims-shots`.

## Where to work

This session's own checkout, detached at the frozen head (fetch branches by
name, never everything). Heavy cargo work takes a slot
(`local-scripts/with-build-slot.sh`), `CARGO_INCREMENTAL=0` and
`CARGO_BUILD_JOBS=2`: a release build of this tree ran out of memory on a
machine like yours. Throwaway probes go on a branch of your own,
`newverbs/review-claims-<six random letters>-probes`, pushed often, since this
machine can go away, and never merged. That is your permission to push there.
Read `git status` before each commit: no build output in it. Push nothing to
the unit's branch and post nothing on GitHub. Your commits carry no
Co-Authored-By or session trailer, and nothing that you write says which model
you are.

## Claims to falsify

Run things. A claim that you broke with a probe, a mutant or a measured wrong
value counts as DEMONSTRATED; say which it is.

1. **The document never says `Holds` where the part does not release or has
   less draft than claimed**, and never `Violated` where it does: parts of your
   own, upright, turned, far from the origin, patterned, placed as an
   instance, mirrored, with parts of several bodies. Main decides many more
   releases since PR 11890: do the examples that the docs, the guide and the
   tests give as not decided still say what the kernel says?
2. **A verdict that was not decided is never read as holding**, by the document,
   Python (truth value and comparisons included), the viewer's row and counts,
   a Monte-Carlo run, and a parameter box on intervals.
3. **The pull's datums read with `twice = false`** (`claimed_pull`) give the
   right direction, and the right derivative and key, where a draft reads them
   with `true`. Find the case where the two differ.
4. **A claim is answered anew when anything that it reads changes, and not
   otherwise**: the pull, the angle, the selection, the body, a variable
   behind any of them, the tolerance.
5. **What fails is named right**: the faces, the line's two points, the gap,
   the reach and the shortfall, after the part moves, and on each placed copy
   in the picture.
6. **Edits keep a claim whole**: re-picking its pull in the viewer, a pull
   seated at a role, deleting or renaming what it reads, undo, copy of a part,
   save and load, an old file.
7. **"Neither answer depends on which way the pull runs"** is true of both
   claims, the whole-body least draft included.
8. **`ReleaseDoor` on `topo::AtRestPolicy` earns its place**, and is the same
   in kind as the doors beside it. Is a dual's "not decided" told apart from a
   kernel that could not decide? Could a caller be misled by it?
9. **Every refusal is typed, true and names a way through**: an angle out of
   range, no faces, a face that is gone, an empty body. `no_faces` is reached
   by no document: should it stay?
10. **The viewer's tool lets a person make, read and mend both claims**
    without a wrong turn: what the first pick means, what is lit, what a
    hidden line looks like, what the row says of a verdict not decided. Drive
    the scripted window if you can.
11. **The tests can fail.** Mutate the lowering, the key, `twice`, the
    verdict's reading in Python and the marks, and name each mutant that
    survives.
12. **The guide and DRAFT-DESIGN.md say what is true**, each example run.

Known to the dispatcher: the author tested neither claim 3 nor the re-pick of a
pull nor a pull at a role. The hosted gate has not run on this head.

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
