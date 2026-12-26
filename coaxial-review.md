# Review: a cylinder about a thread's axis (evgunter/cad PR 11577)

You are one of two reviewers who work at the same time, on the same head and
with the same brief. The project is a Rust B-rep CAD kernel. **Frozen head:
`7ad1129745fd1f9c9b6c4d53e53a52973658d241`** on `newverbs/screw-coaxial`;
review that commit and nothing later. It is stacked on PR 10724
(`newverbs/screw-cut-square`), of which it holds
`3d8265854cbe522951f789c4026918e13dc768f3`: the unit is
`git diff 3d8265854cb..7ad1129745f`. A defect that is only the base's or
main's is a NOTE. The unit's row is
`work/newverbs/a-screw-wall-meets-a-cylinder-or-cone-on-its-axis.md`, and the
design is `[sweep.screw]` in `crates/sweep/README.md`, with what
`crates/geom-brep/README.md` says of a screw's wall. Letter H; a FULL review.
You review and report, and change nothing in the unit.

**Read first, in full:** `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md`
(the second half of your review), `memories/review-and-dependency-policy.md`
and `memories/agent-lane-operations.md`. Then the PR's body and its comments
(`gh api repos/evgunter/cad/pulls/11577`, `.../issues/11577/comments`,
`.../pulls/11577/comments`; only `gh api` works here).

## Where to work

This session's own checkout, detached at the frozen head (fetch branches by
name, never everything). Heavy cargo work takes a slot
(`local-scripts/with-build-slot.sh`); use `CARGO_BUILD_JOBS=2` for the test
binaries of `sweep` and `topo`, which are large, `CARGO_INCREMENTAL=0`, and
`CARGO_PROFILE_DEV_OPT_LEVEL=1`, as ci.yml builds them. Use a release build
where you time things. Put a memory limit (`ulimit -v`) on whatever meshes a
thread at ε 1.37e-12: the base's own test passes 10 GB there. Throwaway
probes go on a branch of your own,
`newverbs/review-coaxial-<six random letters>-probes`, pushed often, since
this machine can go away, and never merged. That is your permission to push
there. Read `git status` before each commit: no build output in it.

**Until you have reported, read nothing of the other reviewer's**: no branch
named `newverbs/review-coaxial-*` but yours, no other session, and no branch
under `analysis/`. If you glimpse any of it, say so in your report. Push
nothing to the unit's branch and post nothing on GitHub. Your commits carry no
Co-Authored-By or session trailer, and nothing that you write says which model
you are, or guesses at the implementer's.

## Claims to falsify

Run things. A claim that you broke with a probe, a mutant or a measured wrong
value counts as DEMONSTRATED; say which it is.

1. **No boolean of a thread and a cylinder about its axis gives a wrong
   body**: union, both differences and intersection, against your own closed
   forms, with tier 3, the solid count, a mesh and a STEP file. Both hands,
   several starts, all three stances of the section (beside, around, across),
   axes that lean and lie far from the origin, cylinders that end below, at,
   within and past the thread, and radii near the root's, the crest's and a
   corner of the section.
2. **Heights that only touch are never read as apart from a real meeting, or
   the other way** (`screw_stand.rs` `screw_parts`, `topo/src/boolean/
   screw_parts.rs`, and `reduce.rs`, where an edge past a thread's end is not
   read against the wall's columns). A miss here is silent. Try a tool face
   that touches the end's plane and leans a little, an axis off the thread's
   by about ε, an end off the plane by 0.1ε to 100ε, and `Beside` sections,
   whose ends are not one flat face.
3. **The columns are the section** (`columns_at`, `ssi/square_row.rs`,
   `locus_certificate.rs`): every crossing of the flat section with the
   circle is found once, a tangency or a corner is never counted twice or
   lost, and the certificate's bound holds against points that you measure
   yourself.
4. **A strip's measure is right** (`props/quad_lane.rs` `stepped_parts`):
   areas, volumes and moments against closed forms, with loops that step up
   and down more than once, touch themselves, or go round more than a turn.
5. **`past_a_screws_faces` (`solid_contain.rs`) is sound.** It takes the side
   at infinity for a point straight out from the axis past every face. Try
   bodies with two threads on different axes, with other faces farther out,
   and a point inside a hollow.
6. **The changes to general readings answer nothing wrongly for any other
   surface** (`curve_face/composite/walk.rs`, `ring_path/spline_wall.rs`,
   `chord_join.rs`, `within_band.rs`): spline walls that are not a screw's.
7. **Every refusal is typed, true, and names a way through that works**: the
   crest's or root's own radius, a cone, a coarse ε. Is a pose near the
   crest's radius ever answered wrongly in place of refused?
8. **The answers do not depend on the order of the operands, on the hand, or
   on where the thread stands.**
9. **The rows filed say what is true**, and a body that is refused is on one
   of them.
10. **The tests can fail.** Mutate `Heights`, the columns, the certificate's
    charge, the strips' sum and the side at infinity, and name each mutant
    that survives. Are the three ε really run, or does a test stand down?
11. **The structure will bear a cone on the same axis**, whose section is no
    line of the chart, and a cylinder of the crest's own radius.

Known to the dispatcher: PR 10724's fix pass and PR 10374's merge are not in
this head. The hosted gate has not run on it. The reds that the PR's body
lists as the base's are believed to be so.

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
