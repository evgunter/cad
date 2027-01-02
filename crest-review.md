# Review: a thread's crest and root are cylinders (evgunter/cad PR 12428)

You are one of two reviewers who work at the same time, on the same head and
with the same brief. The project is a Rust B-rep CAD kernel. **Frozen head:
`17bc5d88db58008756a6432c2c5abf9243da63c6`** on `newverbs/screw-crest`;
review that commit and nothing later. It has main at
`e5ff1672a7399eeb7da76d8e19cfc0449c983208` merged in: the unit is
`git diff e5ff1672a73..17bc5d88db5`. A defect that is only main's is a NOTE.
The unit's row is `work/newverbs/a-side-along-the-axis-draws-a-cylinder.md`,
and the design is `[sweep.screw]` in `crates/sweep/README.md`. Letter H; a FULL
review. You review and report, and change nothing in the unit.

**Read first, in full:** `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md`
(the second half of your review), `memories/review-and-dependency-policy.md`
and `memories/agent-lane-operations.md`. Then the PR's body and its comments
(`gh api repos/evgunter/cad/pulls/12428`, `.../issues/12428/comments`,
`.../pulls/12428/comments`; only `gh api` works here).

## Where to work

This session's own checkout, detached at the frozen head (fetch branches by
name, never everything). Heavy cargo work takes a slot
(`local-scripts/with-build-slot.sh`); use `CARGO_BUILD_JOBS=2` for the test
binaries of `sweep` and `topo`, which are large, `CARGO_INCREMENTAL=0`, and
`CARGO_PROFILE_DEV_OPT_LEVEL=1`, as ci.yml builds them. Use a release build
where you time things. Put a memory limit (`ulimit -v`) on whatever meshes a
thread at ε 1.37e-12: the base's own test passes 10 GB there. Throwaway
probes go on a branch of your own,
`newverbs/review-crest-<six random letters>-probes`, pushed often, since
this machine can go away, and never merged. That is your permission to push
there. Read `git status` before each commit: no build output in it.

**Until you have reported, read nothing of the other reviewer's**: no branch
named `newverbs/review-crest-*` but yours, no other session, and no branch
under `analysis/`. If you glimpse any of it, say so in your report. Push
nothing to the unit's branch and post nothing on GitHub. Your commits carry no
Co-Authored-By or session trailer, and nothing that you write says which model
you are, or guesses at the implementer's.

## Claims to falsify

Run things. A claim that you broke with a probe, a mutant or a measured wrong
value counts as DEMONSTRATED; say which it is.

1. **No boolean of a thread with a cylinder crest or root gives a wrong
   body**: a shank of the crest's own radius on its end, a head on that, a cut
   by planes, by a tap, by a die, and by cylinders a little wider or thinner,
   against your own closed forms, with tier 3, the solid count, a mesh and a
   STEP file. Both hands, several starts and pitches, all stances of the
   section, axes that lean and lie far from the origin, one turn to twenty.
2. **A wall is a cylinder exactly where the author's numbers say so**
   (`Stood::round`, `sweep/src/screw.rs`), and nothing that is only nearly
   parallel is called one. Try sections in turned and moved frames, arcs, a
   side on the axis, two such sides in one line or parted by a tiny step, and
   sections whose crest or root closes on itself from turn to turn.
3. **A point near any cylinder face is read right**
   (`topo/src/solid_contain.rs`, `Carrier::held`). This changes the reading for
   every cylinder face in the kernel, and a wrong answer is silent. Try points
   in band of the surface whose foot is outside the face, on its boundary, in
   band of its boundary and in a hole; bores, bosses, half cylinders, blends
   and a crest that goes round more than once; and the boolean that asks.
4. **The edge beside a crest is a helix within what is claimed**
   (`props/quad/helix_edge.rs`, `ScrewNet::helix`): the volume's and area's
   brackets hold the true value, at each tolerance, and the pad is charged to
   every reader that takes the straight line for the edge.
5. **The new length bound holds** (`carrier_metric_length`,
   `topo/src/props/quad_lane.rs`): for every spline edge, at an end on a knot,
   on a repeated knot, past the knots, run backwards, rational weights, and at
   an interval scalar. It is a bound that other proofs rest on.
6. **A cut near a vertex of the edge builds, or refuses by
   `ThreadVertexOnFace` with a distance that does get clear**, and never
   builds wrong. Move the face by what the refusal says, and see.
7. **Nothing that main serves is lost, but for that band**, at 1e-9, 1e-6 and
   1.37e-12: build scenes of your own on both, other bodies with cylinders and
   spline edges included. Is the share of lost heights by pitch what the PR's
   table says?
8. **The test limit that was loosened still bites** (`measures` in
   `sections_swept_along_a_screw.rs`): say how wrong a volume could be and
   still pass, and whether the wider bracket hurts a document that reads a
   thread's volume.
9. **Names hold**: a piece of the edge keeps its name as the thread grows,
   shrinks, changes hand or start, and a selection or a saved file that names
   a crest from before this change reads right or refuses typed.
10. **The PR's table of reds is right**: the two causes named are mended, and
    nothing else is red for a reason of the unit's.
11. **The tests can fail.** Mutate the choice of a round side, the first cut,
    the pad, the length bound and the reading near a cylinder, and name each
    mutant that survives.
12. **The structure will bear an edge stated as a helix**, the next step,
    which needs no vertices: what of this would have to be taken out again?

Known to the dispatcher: the author's suites have not run on this head, and
run while you review; a red that they find reaches you only by your own run.
The hosted gate has not run on it. What the PR's body lists as not built is
on rows, and is no finding unless it is untrue.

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
