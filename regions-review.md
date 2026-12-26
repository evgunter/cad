# Review: a profile may bound several regions (evgunter/cad PR 10225)

You are one of two reviewers who work at the same time, on the same head and
with the same brief. The project is a Rust B-rep CAD kernel. **Frozen head:
`1a346b82d746b36e1379439610725eca20df3686`** on `newverbs/profile-regions`;
review that commit and nothing later. Its base is main at
`2fbbdaef7aa0cffcf447b1b09da8002c5cb41423`: a defect that is only main's is a
NOTE. The unit's row is
`work/newverbs/a-word-sketched-as-one-profile-refuses-multiple-outer-loops.md`,
and the design is in `crates/profile`'s and `crates/editor-core/src/names`'s
READMEs (NS3 for a cap's name). Letter H; a FULL review. You review and
report, and change nothing in the unit.

**Read first, in full:** `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md`
(the second half of your review), `memories/review-and-dependency-policy.md`
and `memories/agent-lane-operations.md`. Then the PR's body and its comments
(`gh api repos/evgunter/cad/pulls/10225`, `.../issues/10225/comments`,
`.../pulls/10225/comments`; only `gh api` works here).

## Where to work

This session's own checkout, detached at the frozen head (fetch branches by
name, never everything). Heavy cargo work takes a slot
(`local-scripts/with-build-slot.sh`); use `CARGO_BUILD_JOBS=2` for the test
binaries of `sweep` and `topo`, which are large, and `CARGO_INCREMENTAL=0`.
Use a release build where you time things. Throwaway probes go on a branch of
your own, `newverbs/review-regions-<six random letters>-probes`, pushed often,
since this machine can go away, and never merged. That is your permission to
push there.

**Until you have reported, read nothing of the other reviewer's**: no branch
named `newverbs/review-regions-*` but yours, no other session, and no branch under
`analysis/`. If you glimpse any of it, say so in your report. Push nothing to
the unit's branch and post nothing on GitHub. Your commits carry no
Co-Authored-By or session trailer, and nothing that you write says which model
you are, or guesses at the implementer's.

## Claims to falsify

Run things. A claim that you broke with a probe, a mutant or a measured wrong
value counts as DEMONSTRATED; say which it is.

1. **How deep a loop is nested says what it bounds, and is read right**
   (`crates/profile/src/validate.rs`). Draw many loops: islands in holes in
   islands, a loop close inside another, arcs that bulge past their chords,
   a small loop beside a large one's concave side, loops that touch or cross,
   all three ε that the tests run at. An undecided nesting must refuse, and
   never be guessed.
2. **Every sweep builds one sound solid for each region** (`swept::lay_lamina`,
   extrude, partial and full revolve, path sweep, tube): volumes against your
   own closed forms, orientation, shells, tier-3 validation, and what a
   boolean, a mesh, a STEP file and a fillet then make of such a body. Regions
   on the axis beside each other, an island in a hole of a revolve, one region
   that touches the axis while another does not.
3. **Loft and station sweep refuse several regions typed, before anything
   else**, and the refusal is true and names a way through that works.
4. **No name, verdict or refusal depends on the order in which the loops are
   written**, nor on how many there are.
5. **Only two kinds of edit rename a cap**: another step comes to open the
   region's outer loop, or a new loop is drawn round the region. Look for a
   third: deleting a loop, moving one out of another, splitting or merging
   regions, reordering, turning a hole into an island, editing a part that
   another document uses.
6. **A selection that names a cap selects that cap and no other**, after an
   edit, through a boolean, a pattern and a part, and after a save and a load.
   An old file refuses to load typed, with a message that a person can act on.
7. **No reader still takes the first loop for the outer one**, or indexes a
   parallel list by loop number and means it. Read the crates for it in a way
   that the PR's own searches could not, the viewer and Python included, and
   the code that main added lately.
8. **A profile of one region gives what it gave**, but for how its caps are
   spelled.
9. **`wrong_among`'s exception is rightly gone**: with several outer loops
   closed, a sliver beside one still being drawn is refused, and nothing that
   can still be completed is.
10. **The structure will bear what comes next**: text in a sketch (some dozens
    of regions from a font), and a profile that holds a spline segment. What
    costs more than its share at 100 or 1,000 regions? Is "which loops make a
    region" answered in one place?
11. **The tests can fail.** Mutate the nesting rule, the lamina, the region in
    the name and the refusals, and name each mutant that survives.

Known to the dispatcher: the head conflicts with today's main in 7 files and
is behind it, and the author merges main after the reviews. The hosted gate
has not run on it. The failures that the PR's body lists are believed to be
main's.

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
