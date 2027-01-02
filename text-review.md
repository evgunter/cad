# Review: a document holds texts and fonts (evgunter/cad PR 12429)

You are the one reviewer of this unit. The project is a Rust B-rep CAD kernel
with a document, Python and a viewer over it. **Frozen head:
`a2a9973ce69` (full id by `git rev-parse`)** on `newverbs/sketch-text`; review
that commit and nothing later. Main is merged in, so the unit is
`git diff 79a31848b9d...a2a9973ce69`. A defect that is only main's is a NOTE.
The unit's row is
`work/newverbs/a-sketch-holds-text-in-a-font-that-the-document-carries.md`, of
which this is part 1 of 3, and the design is `docs/DESIGN.md`
`[variables.text]`, `[variables.kinds]`, `[variables.elsewhere]` and the
clauses on documents, pins and recipes, with `crates/editor-core/VARIABLES.md`
and `crates/editor-core/src/names/README.md`. Part 2, which draws with it, is a
draft (PR 12436): read it only to see what this has to bear. A FULL review. You
review and report, and change nothing in the unit.

**Read first, in full:** `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md`
(the second half of your review), `memories/review-and-dependency-policy.md`
and `memories/agent-lane-operations.md`. Then the PR's body and its comments
(`gh api repos/evgunter/cad/pulls/12429`, `.../issues/12429/comments`,
`.../pulls/12429/comments`; only `gh api` works here).

## Where to work

This session's own checkout, detached at the frozen head (fetch branches by
name, never everything). Heavy cargo work takes a slot
(`local-scripts/with-build-slot.sh`), `CARGO_INCREMENTAL=0` and
`CARGO_BUILD_JOBS=2`: a release build of this tree ran out of memory on a
machine like yours. Throwaway probes go on a branch of your own,
`newverbs/review-text-<six random letters>-probes`, pushed often, since this
machine can go away, and never merged. That is your permission to push there.
Read `git status` before each commit: no build output in it. Push nothing to
the unit's branch and post nothing on GitHub. Your commits carry no
Co-Authored-By or session trailer, and nothing that you write says which model
you are.

## Claims to falsify

What is saved in a user's file is hard to change later, so the first four
matter most. Run things. A claim that you broke with a probe, a mutant or a
measured wrong value counts as DEMONSTRATED; say which it is.

1. **A document that holds a font has the same bytes, pin and answer on every
   machine, and after every save and load**: as a file, in a store, through a
   history, as a part pinned by another document, split out and inlined. A
   font's bytes are never lost, and never exchanged for another's.
2. **No font goes about without its bytes.** `Font` is read from its two hashes
   with an empty file that a later step fills in. Find a way by which an
   unfilled one reaches a document, an edit, a comparison or a hash: every
   `Deserialize` of a document, an edit or a history, in Rust, in Python and in
   the viewer. Two files are equal when their hashes are: where is that wrong?
3. **Files from before this change read as they did, and write the same bytes**;
   and a program from before it refuses a new one whole. Build main and try:
   nobody has run an old build on a new file.
4. **A file or a store that is wrong refuses typed and by name**: a font that is
   missing, unused, of other bytes than its name says, twice, in bad base64,
   in capitals, empty or very large; a store whose write stopped half way, or
   with a file changed, or two writers at once. Nothing is written over or
   half written, and a version never names a file that the store lacks.
5. **A character's identity is never reused and stays with its character**:
   edits at the beginning, the middle and the end, of repeated letters ("aab"
   to "ab"), a whole rewrite, undo and redo, a copy of a part, two documents
   joined, and characters that are more than one code point (a letter with a
   combining accent, an emoji). Is the identity of a `char` the right unit, when
   a later part has to name what a letter draws?
6. **What the edit log and the history cost**: an edit spells a font with its
   bytes. What is the size of a history, a file and a store after fifty edits
   beside a font of 1 MB, and how long do a save, a load, an undo and a pin
   take?
7. **Every pass over variables knows the two new kinds**: rename, delete, copy,
   splitting out, inlining, groups and repetition, listings, refusals, tags in
   Python, the viewer's panes. Look for a `match`, a `matches!` or a list that
   fell through to a default.
8. **`persist::Version` lost nothing that `load_canonical` gave**, in any caller.
9. **The shipped font is right**: each of the characters that it claims is there,
   none that it has is wrong or the image of another, the script draws the
   committed file again byte for byte, and it has a licence that lets the
   project ship it.
10. **The structure will bear parts 2 and 3 and what follows**: a font read from
    another document, a person's own font cut down to its characters, a second
    reader, a file that is not a font. What would have to be taken out again,
    of what is saved above all?
11. **The tests can fail.** Mutate the checks on save and load, the fill, the
    identities and the store's order of writing, and name each mutant that
    survives.
12. **The body, the docs and the stub say what is true.**

Known to the dispatcher: 720 related tests pass on this head at the default
tolerance. The slow set, the two other tolerances, the viewer's tests, the
Python suite and the hosted gate have not run on it. Run the Python suite and
the viewer's tests if your machine bears them, since callers in both moved.
Nothing draws with a text yet, on purpose.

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
