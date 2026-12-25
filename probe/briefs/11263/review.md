You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11263, at the FROZEN HEAD that your prompt names. It is stacked on PR 11167, which is stacked on PR 11156, and the three land together: **your diff is `git diff <head of 11167> <head of 11263>`.** The two below have reviewers of their own; report what you find in them, but don't review them.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A Boolean draws the curves where two solids meet onto their faces, as segments. The join (`crates/topo/src/chord_join.rs`, `ChordJoiner`) takes the segments one after another. A segment starts as two lone vertices, each a ring of one point, called struts or pierce rings; a joined segment is an edge. When a run of edges closes, it divides its face in two, and `rehome_rings` puts every other ring of the old face into one of the two pieces. On main a ring's side is read at its vertices, or on a curved face by a path to a point of the old outline. Four kinds of ring have no vertex that says a side, since every one lies on the run, and which of them a join meets depends on the order of its segments. This PR gives such a ring its side by its own middles, by the face that holds its partners, by the new face, or by the segments still to be joined to it.

A second setting: the kernel certifies a document over a box of parameters. It runs once on numbers (a member, `f64`) and once on enclosures (`Sym<Interval>`), and a leaf certifies only where both leave the same record of decisions and the box leaves nothing undecided. So an answer over a box must be every member's answer.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/topo/src/loop_side.rs` whole. In `chord_join.rs`: `rehome_rings`, `home_by_partners`, `home_by_segments`, `StillToJoin`, `path_ring_side`, `ring_in_face`, `ring_side`, `side_of_run`, the pending rings and who reads them later, and every caller that hands segments still to be joined. `boolean/join.rs`: how a segment's two halves are matched, `SolidJoin::keeps_together`, what refuses at the end. `boolean/fate.rs`, `rehome` and `cut`.
- `climb_agreeing` in `crates/geom-core/src/ladder.rs`, `k_stats::read_in_turn`, ERROR-DESIGN's E6.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11263 --jq .body`, `gh api repos/evgunter/cad/issues/11263/comments`), and the rows of `work/` in its diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **No ring is put on the wrong piece, or it is loud.** For each of the four ways in: can the ring, or the segment that speaks for it, cross the division? A run that crosses a segment still to be joined; two segments whose curves meet; a segment matched to the wrong partner, or whose two ends are the same vertex or two ends of one ring; an edge that runs along the division for part of its length; a middle within the band of the run. The body says that a wrong side given by `home_by_segments` is refused later in all 34 bodies: find one that is not, over other families than `inset`. A silent wrong body is a MAJOR.
2. **A partner's face is the ring's face.** `home_by_partners` measures nothing. Every segment of `later` lies whole in one piece when the rings are homed; its two halves were in one face before this division; the list leaves out exactly the segments that it must (halves in two faces). Look at a face divided twice, at a ring that has partners in several rings, at a hole that moves with a run round it.
3. **Whom a waiting ring waits on.** A ring on the edge of a hole goes with the hole when a later run goes round it. Can it wait on an edge that is gone, split or in another face by then? Is a ring that is left pending always met again, or refused at the end?
4. **One reader, one ladder** (`side_of_an_uncrossed_ring`): a point is gone past only where every member leaves it in band; the vertices must agree, and the middles; the record holds one answer under one name. Over a box: can it answer where a member answers the other way, or go past a point that a member decides? At a point: is what main answers still answered alike? What do `RingSaid`'s six arms become in each of the three callers?
5. **A path and the new face never say two sides** of a ring that both can read: a cylinder, a cone, a torus, a sphere; a new face that is an annulus, one that crosses the seam, one that holds a pole; a ring that touches the run.
6. **Nothing hangs on the order**: of the rings, of the segments, of the operands, of the corners at which a sketch starts. `join_segments_in_order` (feature `sweep-testing`) sets the join's order.
7. **The nine operations that main builds and this refuses are of the two rows named, and no body differs from main's.** Look where the author's draws don't: curved polygons on a common plane (arcs beside straight segments), three or more pieces that touch at corners, prisms cut by tilted planes, solids with holes in both operands.
8. **The rows can fail**: two or three mutants that the body does not list.

**Weigh in the style lane:** Q1 (five ways to one answer: which of them would a simpler order of the join, or one reader that is always asked, make needless?), Q2, Q4, Q5, Q7, and whether the doc comments of `rehome_rings` can be followed by someone who has not read the PR.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one randomized hunt over Booleans at `f64`, whole chains among them, main against the head, with families of your own (claim 7), in several orders of the join (claim 6), volumes and cells compared; chosen poses for claims 1 to 5, some of them over a box; the mutants. Generators to start from: `crates/sweep/examples/` on `review/join-order` and `review/fate-cut` (their `probe/` READMEs say how they are run). Don't run whole suites: they pass, 13,900 of 13,900. sweep's `all` test binary takes over 8 GB in rustc: leave it, and link a small example of your own.
- Known, and not this change: `chain/50` step 11 and `chain/70` step 9 refuse on main (PR 11174 mends them). Other reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/ring-goes-with-its-partner` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
