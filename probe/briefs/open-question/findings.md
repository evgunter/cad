# The orchestrator's decisions (2026-12-27, 00:1xZ)

The report follows whole. The verdict stands: 1ca79758a1c does not merge.

- **MAJOR-1: fix, by the ring PR first.** Its question ("tangent along no curve", from the pose's critical gap) has to answer for each partner in the table: cylinder, ball, cone, torus, off the axis. Every scene of the table is then a row of that PR or a run in its body, with the drive's half applied: the flange with a filleted hub and a bolt hole, the drilled disc with a rounded rim, the two rounded pegs, the ring and rod that read no variable beside a rod that does. For each: certified and refused leaves on main and with both halves. The section door of the same operation reads the same gap right after (`TorusPairRead::CylinderGap`, `SphereGap`): ask it once for the pair, and let the second reader take the answer. The work row's "No document is known that loses one" goes.
- **The witness in band** goes through to the leaves, as told at 00:02Z. `a_witness_that_leaves_a_question_open_has_no_branch` then holds `Unread` and `Unanswered`, and a second row holds the in-band case. The reviewer's second point: a witness `Undecided` beside a leaf that answers is a turn, and refuses that leaf for good. Run the in-band rows and say whether any leaf there ends so, and whether main did the same.
- **MINOR-1: a row and the doc, not this PR.** One function in `k_stats` that says what a record leaves open, for its four homes (style 1), is a unit of its own, P1, after the one-holder PR lands (it moves the same file). Here: the module's doc says *Not yet* with a link to that row, and names the second gap by its row.
- **MINOR-2: fix.** The fuzz's copy of the driver's rule takes the new rule, and says whose copy it is; `two-ladders-in-a-row-certify-past-…` gets what you measured, and closes if its "Done when" is met. It is ATTEMPTS' row: a line in `work/attempts/log.md`. `AGREEING_RUNGS` joins the list of searches, with what it costs.
- **MINOR-3: fix.** A node that fails keeps its class and cause: the open question is read only where the node built. Say why that is sound (a failed node certifies nothing already).
- **MINOR-4: a row for each of the four, or the condition goes.** `certifies` left out must be seen by a node that certifies nothing and leaves a question open.
- **MINOR-5: fix.** The sentence names the node and, where the record has them, what was asked of which faces; and a way on that is true (the bodies moved clear of each other, or the pair not united). It does not say "at these nominals" where no nominal would help.
- **NOTE, parts:** a part's own evaluation is shielded, so the same bodies inlined refuse and as a part do not. Look whether that hides a wrong certificate, and file it if so (P1, a soundness question). Say what you found either way.
- **NOTE, `range`:** `range::admit` greys the button by the same rule: one row that holds it.
- **Style 2 to 8: fix all.** 6: keep what the in-band witness makes live again, and drop the rest. 7: delete both, with their row.

---

# Review: no leaf certifies over an open question
Frozen head `1ca79758a1c`, base `06d75d6dd30`.

**Verdict: NOT-MERGEABLE-AS-IS**, for MAJOR-1. The leaf half of the rule is right as far as I could push it. The witness half refuses whole drives of everyday parts that the base certifies, rightly.

Probes are pushed to `review/open-question` (`787a0d903f7`):
- `crates/editor-core/tests/rv_open` holds the scenes.
- `drive.rs` has a run-time switch, `RV_M`. Unset is the head, `base` is the previous rule, and the rest are the mutants.

"Base" below is one of two things, and each line says which:
- **base file**: the base's own `drive.rs` in the head's tree. It is the only non-test kernel source that the diff changes.
- **switch**: the previous rule restored behind `RV_M=base`.

The two agree on the rod and ball scenes, which I ran both ways.

## MAJOR

**MAJOR-1. One `GLUE_PAIRS` pair that no arm reads refuses the whole drive, for documents that the base certifies rightly.** DEMONSTRATED, sure.

The site is `glue.rs` `distinct`: `TangencyFailure::Unsupported` gives `Unread` for a torus against an off-axis cylinder, ball, cone or torus, wherever the two face boxes meet. No tolerance or box moves it. The head refuses every scene in the table at each width I ran there. Drives had at most 4 leaves. Certified / refused leaves:

| Scene | Base |
|---|---|
| Rod in a ring's hole, off its axis | 1/0 at ±1e-6 and ±1e-3 (base file) |
| Ball in a ring's hole, off its axis | 1/0 at ±1e-6; 0/4 at ±1e-3 (base file) |
| Small ring inside a big one, off its axis | 1/0 at ±1e-6; 0/4 at ±1e-3 (base file) |
| Two unlike rings side by side, apart | 1/0 at ±1e-6 (switch) |
| **Flange with a filleted hub and a bolt hole, thickness varied** | 2/0 at ±1e-6, 1/0 at ±1e-3, 0/4 at ±1e-5 (switch) |
| **Disc with a rounded rim and a drilled hole, thickness varied** | 1/0 at ±1e-3 (base file); 0/1 at ±1e-6 (base file) |
| Two rounded pegs set diagonally, with or without a plate | 2/2 at ±1e-6 (switch) |
| **Ring and rod that read no variable, beside a separate rod that does** | 1/0 at ±1e-6 and ±1e-3 (base file) |

The certificates are right: in each scene the two faces share no point at any member, by the dimensions. In the last scene every member is one and the same build at the open node, so no other member could answer the question.

It corrects the new work row, which says "No document is known that loses one".

**Your three questions**
1. *Links and cone.*
   - Unlike rings side by side, and one inside the other, certify at ±1e-6.
   - Hooked links did not certify on the base: alike at ±1e-6 and ±1e-8, unlike at ±1e-6. Their leaves end undecided.
   - A cone in a ring's hole did not certify at ±1e-3, ±1e-5 or ±1e-6, nor a countersink beside a filleted boss at ±1e-3, ±1e-5 or ±1e-6.
   - The head refuses all of these too, so what they lose there is a possible certificate, not one I saw.
2. *Is the pair shown apart by something already read?* **Yes for the cylinder and the ball**, by the section door of the same operation, which runs just after the glue.
   - `TorusPairRead::CylinderGap` and `TorusPairRead::SphereGap` read `Positive` on the same node's record that holds the `Unread` name (`RV_DUMP=1`).
   - `pair_section/gap.rs`'s module doc says what the cylinder's gap decides: "whether the two surfaces are tangent", which is the glue's own question. It is not "apart": it is also `Positive` for a ring that crosses a rod's wall, where the glue is unread and the head refuses.
   - For a cone or a second torus the record shows only the axes' pose (`AxesTilt`, `AxesOffset`), and no gap.
3. *An everyday shape without a ring.* Yes: the flange, the drilled disc and the pegs above.

**On the planned cure** (the witness refuses for `Unread` and `Unanswered` only): it does not touch MAJOR-1. Every open question I found at a witness is `Unread`. Two things follow from it:
- `a_witness_that_leaves_a_question_open_has_no_branch` expects `Undecided` to refuse, so it has to change.
- A witness `Undecided` beside a leaf that answers is a turn, and refuses that leaf for good at every width (`a_candidate_the_leaf_leaves_unread…` holds this). Check that on the in-band rows.

Your three slow reds are counted as known. I did not run them.

## MINOR

**MINOR-1. `open_question` does not see an `Unanswered` verdict that a door takes off the record.** DEMONSTRATED at the doors (`rv_open` `doors`), sure. No document found.
- An inner question that ends unanswered leaves 1 verdict when asked bare.
- It leaves 0 inside a `read_in_turn` attempt that answers: `read_in_turn_with` hands on escalations and `Unread` names only.
- It leaves 0 under a `read_candidate` that answers `Clear`: `Frame::rests_since` counts no `Unanswered`. An inner *unread candidate* in the same place is kept.
- So the module doc's "Clause 1 holds of the questions that end on no margin as well" claims too much. The open P1 row `an-agreeing-ladder-passes-a-face-whose-search-for-a-point-was-left-open` is a second known gap in it.

**MINOR-2. The unit closes most of a P1 row that it does not mention, and leaves a fuzz asserting the old rule.** DEMONSTRATED, sure.
- `work/attempts/two-ladders-in-a-row-certify-past-…` is about box and witness leaving one rung open alike.
- `geom-core/tests/agreeing_ladder_members_fuzz.rs` holds its own copy of `classify_replay`. With the head's rule put into that copy, `in_a_row` counts 0 false certificates, and it and `a_ladder_open_in_the_box_and_its_witness_is_certified_past` go red with "cured".
- That row also warns of the cost: a rung on a limit at every member then certifies no box. The head takes that cost, and its list of searches omits `AGREEING_RUNGS`.

**MINOR-3. A failing node loses its cause.** BY-INSPECTION, sure.
- Read (1b) comes before the error arms. A reader that refuses through `k_stats::ask` records `Unanswered` exactly when it refuses on no margin, and that refusal is often the node's error.
- Such a leaf used to end as `Unsettled::Failed { class, cause }`. It now ends as `Unsettled::Undecided`, so the budget refusal no longer says why.

**MINOR-4. Four mutants survive all 25 rows of `drive::tests`.** DEMONSTRATED, sure for those rows; I ran no integration row against them.

| Mutant | Result |
|---|---|
| No candidates | red, 3 rows |
| No unanswered half | red, 2 rows |
| The turn's exception left out | **survives** |
| Witness check before `first_unusable` | **survives** |
| `certifies` left out of the witness's check | **survives** |
| `certifies` left out of (1b) | **survives** |

**MINOR-5. The refusal is a dead end.** DEMONSTRATED (the sentence), sure.
- "its search for the face pairs whose boxes meet, read for glue left one that no reading decides — there is no branch to certify leaves against at these nominals" names no faces and gives no recourse.
- "At these nominals" suggests that moving them would help. For an unbuilt arm it does not, unless the boxes part.
- The unanswered half, "a question that it asks ends without an answer", names nothing at all.

## NOTE
- **Who else builds a witness** (by inspection, likely). `RangeSearch::new` and `range::admit` refuse with the same sentence, so the viewer's `range?` button is greyed by it. Monte Carlo asks `first_unusable` only and is unaffected. I did not trace the sensitivities or clearance callers.
- **`certifies` is one set in all three places** (by inspection, sure).
- **Order in `classify_replay`** (by inspection, likely). Sound: a turn at the node outranks an open question, though not an escalation. A poisoned node is skipped.
- **Parts** (by inspection, likely). A part's own evaluation is shielded (`eval/parts.rs`, `_shield`), so an open question inside a part refuses nothing, while the same bodies inlined refuse the drive.
- **The brief's "flush pair on splines"** (by inspection, likely) reaches no drive. `flush_at_rest` runs only in the product gather, and its pairs are plane, cylinder and sphere faces.
- **`FACE_POINTS`.** I found no document that leaves one. A flange's own hole filled leaves nothing open.
- **Corpus witnesses** (demonstrated). 0 open questions at any site in the 42 documents, the stage-6 ones included. That agrees with the author, but the corpus holds no off-axis torus pair that leaves one.

## Style
Exercised: Q1, Q2, Q4, Q5, Q7. The first three matter most.

1. **Q1, sure. "What does this record leave undecided" has at least four homes that disagree**: `drive::open_question`, `Frame::rests_since` (no `Unanswered`), `read_in_turn_with`'s own filter (`Unread` names only), and `drive::log_read`. The `unread` closure in `open_question` is `rests_since`'s again. MINOR-1 is what the disagreement costs.
2. **Q1, sure. The driver's rule is copied in a test of another crate** (`agreeing_ladder_members_fuzz.rs`, `classify`, "What the driver makes of a leaf"). Nothing ties it to the driver, and this unit made it stale.
3. **Q4, sure. Prose that still says two unread alike certify:**
   - `topo/src/stands.rs:381-383`: "Where both do the two records are alike, and the leaf certifies."
   - `topo/src/stands.rs:515`, the *Not yet* in `ladder_agreeing`.
   - `geom-core/src/ladder.rs:1014`: "so that a box and its witness that both leave it so agree".
   - `work/attempts/a-question-unanswered-over-an-unread-candidate-counts-as-final.md`, second bullet: "refused with no cue to split".
4. **Q4/Q5, sure. `WitnessDoesNotBuild`, `does_not_build` and `witness_does_not_build` now also name a witness that builds.** The variant's doc has to say so in two sentences.
5. **Q4, sure. Half-updated callers.** `pncad-py/src/py/mod.rs` was updated, with one line left overlong. `pncad.pyi:1304` and `:4163`, `py/range.rs:480` and `:931`, `range.rs:670`, `:815` and `:990`, and `drive.rs:575` still say only "does not build" or "not usable".
6. **Q4, likely. Text about a leaf judged against a witness that left one unread**: `FlipEvidence::both_answered`, `contained`'s doc and `a_leaf_refused_on_what_the_witness_left_unread…`. On the frozen head no drive reaches it. The planned cure makes it live again for `Undecided`.
7. **Q7, sure. `Comparison::unread` and `FirstTurn::unread`** (`resolve/vdiff.rs`) lost their only production caller. One test row and a doc link keep them.
8. **Q2, unsure. `Unsettled::Undecided`** is documented as "a decision of its own came back indeterminate", and now also covers a search that ran out.

The class: the rule changed in one function, while its copies, its vocabulary and its prose in three other crates stayed.

## Ran, and only read
- **Ran**: 19 scenes across the head, the switch and the base file (not every scene at every setting); the corpus witnesses; `drive::tests` under the six mutants and the previous rule; the ladder fuzz under both rules; the door probes.
- **Not run**: the tour's `lanes_at_the_nominal`. I started that build and stopped it unfinished to send this. The slow-set drive documents are left to the hosted and author's runs. No range or Monte Carlo run was made.
- **Only read**: ERROR-DESIGN E6, the doors of `k_stats`, `glue.rs`, `stands.rs`, `census.rs` and `parts.rs` in part, and the Python stubs.
- No run of mine is pending.
