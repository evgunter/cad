You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10682, at the FROZEN HEAD `e0c292b89766aad236645381cb0b5ad930cedcc7`, against its merge base with main, `214839a046ed712f22e7d778ff93b483e636dab5`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A split cuts a body with a plane. Its reduction puts a null edge (an edge of no length between two copies of one vertex) wherever the plane crosses the boundary; its join then runs chords across each face between two crossings, until the null edges close into section polygons. The join used to sort ALL crossings of the cut by their coordinates in the plane, and paired as it swept. Two crossings on different faces that share a coordinate in truth were ordered by rounding at `f64` and proved tied over a parameter box, so the two records parted; and at `f64` alone the wrong order refused valid cuts. This PR takes the global order out: each face's crossings are paired first, along that face's own section; then pairs whose crossings lie on two loops are joined, the rest after; and where a chord still divides a ring, the join reads which piece holds the outer loop.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/topo/src/splitting/join.rs`, whole, with `order.rs` and, in `crates/topo/src/chord_join.rs`, `JoinPlan::unsided`, `ChordJoiner::join`, `place_piece`, `rehome_rings`, `loop_holds_outer`, `IslandReading::of_closed_loop`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10682 --jq .body`, `gh api repos/evgunter/cad/issues/10682/comments`).

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **Once no pair spans two loops, every ring the plane crosses is part of the outer loop, wherever the section meets the outer loop at all** (`join`'s module docs argue it by kind of face). Look for a face where it fails: an island's rim against the outer loop, a hole within a face whose section never reaches the outer loop while another run of it does, a sphere's or a torus's face, a cone through its apex, a wall cut along two rulings, a loop that touches the plane at a vertex and crosses it elsewhere, a face with two section runs that share no loop. What does the split then build?
2. **Where a ring is still divided, the right piece becomes the new face.** `plan.unsided` with BOTH chords minted reads it (`place_piece`). With only ONE chord minted it does not ("a single chord walls off a sliver alone"), and the old re-homing runs. Is that so for every way a plan drops a chord (the skip, a stand-in edge, `Lone`)? And is `loop_holds_outer` right for a loop of several edges, on a plane (two windings against each other, an outer loop of islands, arcs), a cylinder, a cone, a sphere?
3. **The pairing is right on every kind of face, and the same in both lanes**: a face's crossings are handed over in the reduction's record order, two of opposite sense are each other's without a reading, more go along the section. A face within the band of the plane crossed more than twice is now `UnpairedCrossings`; did main build any such body?
4. **Nothing reads the order that is gone.** `Section::regions`' order, `Section::u_ref`, `SplitNaming::sections` and the merge groups now follow the reduction's record order, which is the operand's arena order. A stored name, a replay, a digest, or anything a document compares between two members of a box must not read it. The docs of `SplitNaming` changed what they promise; does some reader rely on the old promise?
5. **No body is lost and none is wrong.** The author's draws are plates, plates with star-shaped or chevron holes, and grazed round walls. Draw what they leave out: islands within holes, faces with arcs in their loops, round and conic walls with several pockets, spheres, two solids in one operand, a plane through vertices and along edges, small and tilted normals; both senses of the normal. Check that the halves sum to the whole, that both pass at rest, and compare with main. State what your draws cannot see.
6. **How a section's two arcs through a cap are stated.** The pairing reads a curved face's section once, over the whole face and at the face's first crossing, and hands that one statement to every chord it pairs (`Pair::section`, `JoinLane::Split(ctx, Some(read))`), where main read it again at each chord's own first vertex. So the arcs are one statement (111 of 111 pairs in the row that counts them). Is anything in `wall_section` read AT the vertex it is handed, or off the face as it stands then (a lever, a reach, an apex, which of two rulings), that a later chord needs read at its own? Does the arc a chord takes still pass its two ends to the band on a face with a long section and crossings far from the first? A face crossed twice, and the boolean, still read at the chord.
7. **The new rows can go red** for what their docs say.

**Weigh in the style lane:** Q1 (the split's pairing against the boolean's; `place_piece` against `join_lone_ring`; is anything of the old order still there in another shape?), Q4 (who still cites the global order, `OrderU`, a "sweep order", or the determinism argument that rested on it: prose, READMEs, `docs/predicate-dimension-audit.md`), Q2 and Q5 (is the module doc's argument by kind of face true, and is it the place for it?), and whether a pair of `(FaceKey, EdgeKey)` handed around as `piece` and `chord` says what it is.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, at most 2 build jobs when memory is short, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading, your draws on this head and on main, and the mutants of claim 7. The author and hosted CI run the suites; don't run them whole.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/second-cut-ties` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
