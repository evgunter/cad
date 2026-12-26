# Review of PR 10708, a document and Python sweep a section along a screw

Head reviewed: `4dbc985daa`, against `58cbc227c`. The review began at `223363eba0`; the dispatcher moved the head once. No Rust source outside `crates/pncad-py` differs between the two.

## Verdict: APPROVE-WITH-FIXES

No wrong body, stale result or wrong name was found. Claims 1, 4, 6 and 8 held. What broke is words, one false premise in the proof code, an unstated gap in the viewer, and tests that cannot see some faults. **Fix M1, M2, M3 and M4 before the merge.**

**No hosted run stands behind this head.** The only check on `4dbc985daa` is `merge ref`, which failed (run 51648417167), and GitHub calls the PR `dirty` against its base branch. It is a draft, so nothing else ran. This verdict covers the diff only; the merge needs a green gate on the merged head.

## Findings

No MAJOR.

### MINOR

**M1. For an outline, the way through "two turns would meet" does not work, and the sentence can be false.** *Demonstrated (`p11`), sure. Matters most.* `crates/sweep/src/screw.rs:376`. The text is the base's; this PR is what puts it in front of someone who writes a document.
- Outline (3,0) (3.5,0) (3.5,-1.2) (3.6,-1.2) (3.6,0.5) (3,1) mm, climb 1 mm: "give a longer climb, or a section that is shorter along the axis". At a climb of 2 mm it is refused as `OutlineOpen`. An outline's rise *is* its climb, so neither edit works alone.
- Outline (3,0) (4,0.9) (4,0.1) (3,1) crosses itself: "two turns of the sweep would meet: the section's step 1 meets step 3 of itself". No two turns are involved (`turns` is 0, which the error holds), and the way out is to draw an outline that does not cross itself.

**M2. The line refusal tells an outline's author to do what the document refuses.** *Demonstrated (`p12`, `p15`), sure.* `crates/editor-core/src/pose2.rs:277-280` and `:296`. A rod about another drawing's leg says "turn about a line of the profile being turned, or of a profile drawn on the same frame".
- The section is a path, not a profile.
- A path on a frame is refused: "a path is drawn on no frame".
- A leg of the outline itself always lies on the axis, so it is refused as `MeetsAxis`, whose own way through ("move it clear of the axis") is impossible there.
- What is left is the outline's x or y axis, moved. The sentence does not say so.

**M3. The proof code trusts that only an extrude makes a `Lateral` face, and this PR makes that false.** *Demonstrated with a hand-made row (`p9`), sure of the fault; I found no document that reaches it. Matters most.* `crates/editor-core/src/coincide.rs:1656-1661`, `slides_along_its_generators`.
- It matches the name `[Lateral(_)]` alone, and `name_screw_sweep` now mints that for a screw's wall.
- Given a boss traced on a rod's wall and a tangency row between them, `prove` answers `Structural(SameConstruction)`. A screw does not slide along its generators, so nothing makes that true.
- No evaluation records such a row today: the profile fails first ("an approx carrier has no axis"), and `trace.rs` refuses a carrier with no closed form. The proof rests on those two refusals and not on its own reading.
- The siblings check the node's kind: `lies_on`'s bounds (`:1841`) and `stated.rs:331`. The premise is repeated at `coincide.rs:58-60` and `:1507`.

**M4. The viewer shows a screw's numbers but not its axis, and nothing says so.** *Read, sure.*
- `axis_said` and `AxisTool::of` (`crates/viewer/src/axispick.rs:500`, `:374`) and `revolve_axes` (`sketch.rs:2496-2530`) take a `Revolve` only.
- So a screw's pane has rows for climb, turns, slides and spin, with no row that says which line is moved, no "pick" door and no axis drawn in the picture. A spring about a drawn leg does not say which leg.
- `combine.rs` answers `None` for `AxisLine` because "a revolve's line is picked by the tool that picks it for a new one", and a screw has no such tool.
- Neither the PR body nor a tracker row names the gap. `a-screw-sweep-defines-no-axis` is about the output only.

**M5. A rod's corner names and a round wire's joint vertices can be wrong with every screw test green.** *Demonstrated by mutants, sure for the screw suite; the rest of editor-core was not run on them.* The code is right today. Both survivors are at this head:
- `eval/anchor.rs` `of_path`, `vertices` taken from the legs reversed: every `LateralEdge` and `CapVertex` of a rod names another corner.
- `names/emit_sweep.rs`, a joint's cap vertex read at `seam` instead of `joint`: two names on one vertex, and the joint's vertex has none.
- `a_rods_walls_are_its_outlines_legs` places walls only. `a_round_wires_two_walls…` counts faces and compares sets of names, and never says where one stands.

**M6. `the_stance_is_in_the_key` passes with the stance out of the key.** *Demonstrated, sure.* `a_document_sweeps_along_a_screw.rs:432`. With `Across` keyed as `Beside` (`eval/mod.rs`, tag 3 made 1) all 16 tests that I ran pass; so they do with `Around` keyed as `Beside` (run at the first head). The keys still differ by the number of slots and the axis's words, or by the section's own key. So the tag looks redundant today and I found no stale result, but the test claims a check that it does not make.

**M7. Python accepts `turns=2**63-1` and stores 2^63, against the comment beside the code.** *Demonstrated, sure.* `crates/pncad-py/src/py/expr.rs:474`. `(n as f64) as i64 == n` saturates, so the largest `i64` passes. `2**53+1` is refused, as "slot turns needs a scalar expression, got a count", which does not say that the number is too large to hold exactly. `2**63+k` goes in rounded by the float path, as before this PR.

### NOTE

- **N1. `True` is one turn and `False` is none.** *Demonstrated.* Before this PR such a slot refused both. It is now true of every plain-number slot. Python's own `float` hint allows it; say whether it is meant.
- **N2. The code that reads a line along an outline's leg never serves a rod that builds.** *Demonstrated.* A leg of the outline touches the axis, and another section cannot read it (`p12`). `PathValue::along` (`anchor.rs:394`) and the `Node::Path` arm of `line_words` change only which refusal is given. Both survive a mutant (leg reversed, at the first head; arm removed, at this head).
- **N3. The body claims a test for the axis that is not there.** *Read.* "They survive an edit of the climb, the hand, the turns or the axis: a test takes a spring from 3 turns to 20, and to the other hand". No test edits the axis and compares names. I did it for a rod with the axis turned round, and they hold.
- **N4. `across_x` is said as "axis x".** *Demonstrated:* `set_param(n, "across_x", …)` on a spring answers "has no slot axis x", a word that Python does not take.
- **N5. An unmapped segment falls back in silence.** *Read.* `screw_refusal` (`eval/wire.rs:6783`) drops a segment that has no piece, and `say_source` then prints the kernel's own index, which reads like the author's step. Every other mismatch in this code panics.
- **N6. Fourteen of the 17 screw tests are in the slow set**, so a pull request's default run has three. The body says so.
- **N7. `eval/mod.rs`, `edit.rs`: the spoken id of a screw refused at insert** has no test for an axis written by name (mutant `edit_scope` survives, at the first head). Only the text is at stake.

## The claims

| # | Claim | Result |
|---|---|---|
| 1 | Key and replay | **Held.** Demonstrated over a prior run, there and back: every slot of a rod, a variable behind the climb and the turns, `Across` and `Path` exchanged in the bytes under one node id. In Python: set a variable, reload, inline, split. **Not reached:** `Beside` exchanged for another stance under one id (a file that reads differently is refused for its unread variable, and no edit does it); undo and redo; copy and paste. See M6. |
| 2 | Nothing meaningless is held | **Held** by insert, by an operand edit, by hand-written bytes, and from Python, each in the document's words. Paste was not tried. |
| 3 | Refusals name the right thing | **Segments held** for a profile drawn either way, a rotated start, a hole first or second, a circle, a rectangle and an outline. A bar's was not reached. **"Every way through works" is broken:** M1, M2. The ways for a spring's turns, an open outline and a zero climb work, or name an edit that builds. |
| 4 | Names hold | **Held.** Rod: 3 to 20 turns, other hand, axis turned round, each face at the same radii. |
| 5 | The walk proves only what is built | **Held for every pair a document can record that I tried; broken at `prove`:** M3. Unproven, rightly: near and far caps of two screws alike, 2 mm × 1 turn against 4 mm × ½, either hand, twin walls, far cap against its mirror image, all before and after an edit. Proven, rightly: a corner on its own cap, a near cap on its own mirror plane. A placed copy was not tried. |
| 6 | Derivatives and ranges | **Held.** Monte Carlo answers; a sensitivity refuses ("a derivative carries no certificate. There is no way through yet"); a stackup refuses in words; a range on the climb or the turns answers `[0, 0]` in under 2 s for two replays. No panic. The walk took 9 s for one turn and 27 s for three, which the filed row covers. The mate solver was not reached. |
| 7 | Python | **Held but for M7 and N1.** One door, the stubs, `ty`, the round trip and both guide blocks pass. The `repr` is `SweepMotion.screw(...)`, with no values. |
| 8 | The old shape | **Held.** Refused: "unknown field `heading`, expected `section` or `motion` … regenerate the file from its source recipe". It does not name the sweep, and helps nobody who has only the file; that is the project's stated policy. **Re-pins moved for that reason alone:** I ran two pin suites at the base and at this head. The eight documents red at both have the same observed values at both, and only `path_sweeps` moved. `m10_p_fence` was read, not run. |
| 9 | The lists are joined | **Joined, except the viewer's axis:** M4. |
| 10 | The tests can fail | **Partly.** Killed: caps exchanged, `Across`'s x and y exchanged, the segments dropped. Survived: M5, M6, N2, N7. |

**Corrections to the dispatch:** the guide has two code blocks and no pictures. "Last three defects … a comparison that failed" is not the shape of M3, which is a premise about who mints a name.

### The NUL mechanism

I could not break it. The author's words are added after the split, so no label or name can inject a mark, and the kernel's text holds none. It is still text parsed back into data: it relies on nobody writing a NUL in a kernel sentence, and on odd parts being labels. I would have `ScrewSweepError` hand over its sentence as parts, words and segments in order. `Display` joins them with the kernel's count and the document maps each segment to a piece. Then nothing is parsed, and a segment with no piece is a visible case (N5).

## Style

Exercised: Q1 to Q8, by reading the whole of the source diff and part of the test churn. The two that matter most are marked.

- **S1 (matters most). A fact about names is held as a comment, and the change that ended it did not find it.** *Sure.* `coincide.rs:1656`. "The one minter of a `Lateral` face" is stated three times and checked nowhere, while two neighbours check the node. The class is a reader that infers the operation from a role. Look at every match on `RoleSeg::Lateral` outside `names/`, and at `role.rs`'s `locator_seg`, which still lists "an extrude, revolve or loft emitter".
- **S2 (matters most). One sentence serves two cases with different ways out.** *Sure.* `screw.rs:376` and `pose2.rs:277`. Both were written for a closed profile and now also speak for an outline, and in each the value that tells them apart is at hand. The class is a recourse reused when a second kind of operand joins. Look at the other `LineFault` and `ScrewSweepError` arms.
- **S3. Text used as a channel for data.** *Sure.* `eval/mod.rs:2541`, above.
- **S4. A default where the rest fails loud.** *Likely.* `eval/wire.rs:6783`, N5. The class is `filter_map` over a map that is meant to be total.
- **S5. "Turned" and "revolve" are left in names and docs that now cover a screw.** *Likely.* `revolve_axis` (`eval/wire.rs:1876`) is a screw's reader as well. The viewer's `axis_said(doc, revolve)` shows what the word costs: nobody looking for "who reads an axis" would think of a screw there.
- **S6. A test's name says more than it checks.** *Sure.* M6, and `a_round_wires_two_walls_are_parts_of_its_one_circle` in M5. Look for tests that compare sets of names across an edit without placing one.
- **S7. The one motion type is a good shape.** *Sure.* `section_seat` decides what a section is in one place, and the edit door, the load door and the refactor doors read it.

## Use

Writing a spring, a rod and a bar from Python took one try each. An M6 rod is a five-point outline whose last point repeats the first one climb up. The climb is therefore written twice, and changing it is two edits, with a refusal in between (M1). For a thread that people will want to re-pitch, that is the roughest edge.

## Run and not run

**Run at `4dbc985daa`:** the 17 screw tests; my probes `p14` and `p6`'s sampled, differentiated and driven; `switch_slots`; `edit_placement_corpus_bits` and `perf2_name_keying_differential` (also at the base); Python's `test_screw_sweep`, `test_path_sweep`, `test_ty`, `test_stubs`, `test_binding_census`; both guide blocks; the Python probes for types, refusals, history and ranges; four of the ten mutants.

**Run at `223363eba0` only:** probes `p1` to `p5`, `p8` to `p13`, `p15`, the walk's cost, and the other six mutants. The machine was not replaced. The Rust source that they cover did not change.

**Not run:** the full editor-core binary (out of memory here), sweep's, pncad's and the viewer's suites, the viewer itself, clippy, a release build. All times are from unoptimised or lightly optimised builds.

Probes: `crates/editor-core/tests/probe_screw.rs` on this branch. Mutants ran against the screw suite without its walk test.
