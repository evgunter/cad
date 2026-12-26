# Review: a screw wall cut square to its axis keeps its screw (evgunter/cad PR 10724)

You are one of two reviewers who work at the same time, on the same head and
with the same brief, each in a cloud session of its own. The project is a
Rust B-rep CAD kernel. **Frozen head:
`3d8265854cbe522951f789c4026918e13dc768f3`** on
`newverbs/screw-cut-square`; review that commit and nothing later. Its base is
`58cbc227c867f8d37870fa34e49b9fba4d33c839` (PR 10374, a section sweeps along a
screw), which has been reviewed and is being fixed on its own branch: a defect
that is only the base's is a NOTE. The unit's row is
`work/newverbs/a-screw-wall-cut-square-keeps-its-screw.md`, and the design is
`crates/sweep/README.md` `[sweep.screw]` and `crates/geom-brep/README.md` C5.
Letter H; a FULL review. You review and report, and change nothing in the unit.

**Read first, in full:** `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md`
(the second half of your review), `memories/review-and-dependency-policy.md`
and `memories/agent-lane-operations.md`. Then the PR's body and its comments
(`gh api repos/evgunter/cad/pulls/10724`, `.../issues/10724/comments`,
`.../pulls/10724/comments`; only `gh api` works here).

## Where to work

This session's own checkout, detached at the frozen head (fetch branches by
name, never everything). Heavy cargo work takes a slot
(`local-scripts/with-build-slot.sh`); use `CARGO_BUILD_JOBS=2` for the test
binaries of `sweep` and `topo`, which are large, and `CARGO_INCREMENTAL=0`.
Use a release build where you time things. Throwaway probes go on a branch of
your own, `newverbs/review-cut-<six random letters>-probes`, pushed often,
since this machine can go away, and never merged. That is your permission to
push there.

**Until you have reported, read nothing of the other reviewer's**: no branch
named `newverbs/review-cut-*` but yours, no other session, and no branch under
`analysis/`. If you glimpse any of it, say so in your report. Push nothing to
the unit's branch and post nothing on GitHub. Your commits carry no
Co-Authored-By or session trailer, and nothing that you write says which model
you are, or guesses at the implementer's.

## Claims to falsify

Run things. A claim that you broke with a probe, a mutant or a measured wrong
value counts as DEMONSTRATED; say which it is.

1. **`geom_brep::screw_stand` is right wherever it answers.** It says where a
   plane or a coaxial cylinder stands to a screw's wall: clear of it, cutting
   it along one row of its chart, or neither. Derive it, then attack it with
   planes a hair off square, axes far from the origin and at every angle, both
   hands, fractional turns, walls whose section leans or curves, cylinders
   within a few ε of a crest or a root, and all three ε that the tests run at.
   A "clear" that is false drops a cut without a word, so hunt for one.
2. **The section of a square plane is the one row that is claimed**
   (`ssi/square_row.rs`, `spline_implicit/square_row.rs`), and what certifies
   it proves it: compare with the true curve from a source that shares no
   code. Is a second piece of the section, or a cut near a wall's end, a
   strut or a corner, ever left out?
3. **The chord's statement and what keeps it are true** (`chord_join.rs`): the
   row on the wall's chart, a rim or a strut whose wall gets a new surface
   slot, and a stated line that may now be run back
   (the topo test that pinned the refusal was rewritten: was that right?).
   Look for a statement kept on a wall that is not the one it was made for.
4. **A screw's wall is never given up or invented.** A cut wall keeps its
   screw where that is true and says so where it is not. Take the results on
   to a second cut, a join, a move, a mirror, a copy, a STEP round trip, a
   mesh, a mass reading and the kernel's validation.
5. **No wrong body comes back.** Tap, die, bar less die, a bar joined on a
   thread's end, over start angles, both hands, a leaning axis, 1 to 40 turns,
   and awkward heights: a plane through a corner of the thread's end, within a
   few ε of it, just past the end, or two planes closer than one climb.
   Compare volumes with an oracle of your own, not only with the kernel's.
6. **What is not served refuses typed, for a true reason, and the way through
   that it names works when you follow it**: a slanted plane, a parallel one,
   a bore or shank of the thread's own radius, two screws, a chamfer's cone.
7. **An edge is dismissed only when it is truly out of the wall's reach**
   (`reduce.rs`, `spline_region.rs`, `spline_trim.rs`).
8. **Nothing changed for walls that are not screws**: lofts, offsets,
   revolved splines, planes and cylinders. The shared code that was touched
   answers as it did, or the change is right and disclosed.
9. **The times are real**: 20 turns of an M6 tap in 1.14 s to cut and 0.36 s
   to finish, the die in 1.36 s and 0.61 s. Which stage grows with the turns,
   or faster than they do, up to 40?
10. **The structure will bear what comes next**: a coaxial cylinder or cone
    that meets the wall, a slanted plane, a thread in a document. Is the
    question of where a surface stands to a screw asked in one place, or in
    several that can disagree?
11. **The tests can fail.** Mutate the stand, the certificate, the dismissal
    and the kept statement, and name each mutant that survives.

Known to the dispatcher: the PR's body is short, and the suites on this head
are not all green. In `topo` 11 tests and in a partial run of `sweep` 12 fail
that are believed to be older than the unit; that is being checked on the
base. A failure that you can show to be this unit's is a finding.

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
