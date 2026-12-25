# Review: PR 10899 at 6790c4bcca6be36d151310f9cf3fd802754951aa

**Verdict: NOT-MERGEABLE-AS-IS**, for finding 1 alone. An instance's reported need is not enough to reproduce the answer that the instance holds. The rest are small fixes.

My rows are on `scalar/review-work-need` (133985b18, from the frozen head). One is red on purpose: `an_instance_at_its_need_carries_the_findings_that_it_carried`.

## Findings

**1. MAJOR, sure, DEMONSTRATED. An instance's value holds findings about what stands beside its part's product, and its need leaves them out.**

The PR's reason for `needed_by_product` is "a node beside the product is none of what an instance holds" (`crates/editor-core/src/eval/parts.rs:1414`; the PR body says "the instance holds none of it"). That is false:
- `PartValue::interference` and `at_rest` come from `checks::at_rest::whole_reading`. It reads `Product::assembles`, every `⊔` that the product does not read.
- `door_rows` is read over the whole part's evaluation.
- All three reach the instance's `carry.findings` through `carry_through`.

Probe: the part delivers the shell that needs 1. Beside it stands a `⊔` of the shell that needs 2 and a block overlapping it. The host has one instance.

| Host run | Reported need | Overlaps carried | Findings from the host's at-rest check |
|---|---|---|---|
| fresh at 2 | 1 | 1 | 1 |
| fresh at 1, the reported need | not printed | 0 | 0 |
| at 1 over the run at 2 | not printed | 1 | not asked |

- At 1 the overlap disappears silently. `product::assemble_gathers` skips a node with no value (`evaluation.stand(id).ok()?`), so there is not even a could-not-look finding.
- The content key is the same in both fresh runs, so what an instance reports at 1 depends on whether it had a prior.
- By reading: `gap_assertions` takes the same evaluation, so an assertion that refuses at 1 could stop quieting an overlap. I did not probe that.

There are two problems here:
- **The need is wrong** (this PR). The need could count the nodes those findings were read from, or the claim could be narrowed to the body, with the docs saying that findings can differ below that. The PR's row `an_instance_needs_nothing_of_what_stands_beside_its_parts_product` pins the current reading. It never runs the host fresh at 1.
- **An instance's value moves with the factor under one key** (there before this PR). That looks like a break of `[failure]`, "whether, never which", at the part seam. The implementer's brief says to stop and tell you about one of those. It owes a tracker row at least. I filed none.

**2. MINOR, sure, DEMONSTRATED by the PR's own rows. The Python docstring says something false.** `pncad.pyi`, `needed_work_factor`: "It does not depend on the factor the run was given, nor on a `prior`." For the whole evaluation it depends on both:
- `test_a_run_says_what_factor_its_answers_needed` gets 2 from a run at 3, and 1 from a run at 1.
- In `a_run_at_the_need_answers_and_a_run_below_it_refuses`, a run at 1 reports 1 alone and 2 over the run at 3.

It holds for one node that has a value. The next sentence of the docstring, on refused nodes, half corrects it.

**3. MINOR, sure, DEMONSTRATED. Joining the needs of several solids is unpinned.** With `need = moved.need` in place of `need.and(moved.need)` in `shell.rs`'s walk over the solids, the PR's four document rows stay green. My row `a_shell_of_two_solids_needs_the_larger` goes red on the mutant (it reports 1 when the bowed solid is first) and is green at the head. Worth keeping.

**4. MINOR, sure. Two public carriers have no row.** In the same mutant build, `Underway::work_need` and `OffsetOutcome::need` both returned `ONE`, and the same four rows stayed green. A search finds no test, Rust or Python, that reads either. So the stopped run of claim 3 is unpinned, as is Python's branch for it.

**5. NOTE, likely, BY-INSPECTION. A user can follow the reported need and meet a refusal that does not name a cap.** One below the need, `IdleAtWall` has `capped() == None`. `WorkNeed`'s doc says so. `pncad.pyi` and `docs/GUIDE.md`, where a user looks, do not. The refusal itself is right by `[failure]`.

## Claims

1. **Need is a function of the input: held for the fit.** By reading: no round reads the allowance, the count is spent before the certificate is tested, `refine_schedule` only inserts samples, and a stall outranks a wall. By running: cylinder, sphere band and two saddles, d = ±0.05, targets 1e-7, 3e-9 and 1e-9, in release. Of 24 fits, 18 answered at a factor of 4, with needs of 1, 2 and 3. Each is bit-identical at its need, and each need above 1 refuses one below. The other 6 refused at 4 and say nothing. All of this is at one ε band. It fails for an instance's whole value (finding 1).
2. **Swallowed refusals: one found, `assemble_gathers`** (finding 1). I found no other by reading: the only document caller of the shell door is `wire_shell`, which propagates, and nothing in `topo` tries a fit and goes on without it.
3. **Everything carries its need: partly settled.** Run and held: prior, drive's store, a family of one member, an `of_record` run, a part, and an instance of an instance (my row). Not run: a stopped run resumed, a fork, a mirror, a placement, a family of several members. By reading, projections and members clone the value, need included.
4. **`ONE` stated by hand: true today, by search.** The fit is reached from `mint_offset` alone, and in a document from the shell alone. `replace_face` and `offset_general` pass the need on. The planar and axial doors take no allowance.
5. **What a reader understands: falsified for a part.** The Rust and Python docs do cover a refused node in the document itself. A host whose part refused something beside its product is told nothing.
6. **No key moved: held by reading only.** Keys are computed before the op runs and none hashes the need. I did not compare keys or bytes beside the merge base. `Duplicate::check`: I found no way for two leaves to differ in need alone.
7. **Python: read, not run.** Apart from finding 2 the stub, the census entry and the error path look right.
8. **A ninth mutant:** finding 3, and two more in finding 4.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7.

- **Matters most. Likely (Q2, Q7).** `impl From<Vec<EdgeJoin>> for StagedMove` (`replace_face.rs:2335`) turns a bare `.into()` into the claim "no question here reads the factor". When the axial or planar door gains such a question, those calls still compile and report 1. `VerbOut::need: ONE` in the blends, booleans and drafts is the same class, though there it is at least spelled out.
- **Sure (Q1, Q2).** "The shell is the one operation that reads the factor" is written by hand in `VerbOut::need`'s doc, at `NodeErrorKind`'s `Self::Shell` arm in `eval/mod.rs`, and in `evaluate`'s Python doc. Nothing ties them together.
- **Sure (Q3).** `an_instance_needs_nothing_of_what_stands_beside_its_parts_product` compares needs, never what the instance answers at that need. That is how finding 1 got through.
- **Unsure (Q5).** `needed_by_product` skips an upstream node with no value (`if let Ok(stand)`). Once the product has gathered I would expect that to be impossible, so it could fail loud.
- **Unsure (Q7).** One idea has three names: `Stand::need`, `Evaluation::work_need`, `needed_work_factor`.
- On your question about the fields: returning the need beside the answer looks right to me, and I found no smaller form.

## Executed
- `editor-core`, dev build, default ε: the PR's four rows, all four of `a_capped_node_is_asked_again`, and my three. All pass but finding 1's.
- `geom-brep`, release: the four existing `a_cap_reached` rows and my four real-fit rows. All pass.
- One build with three mutants together (findings 3 and 4), reverted afterwards.
- `scripts/work.py lint`: ok.

My rows are slow (up to 250 s each) and are not in `.config/nextest.toml`'s slow set. My first real-fit sweep, 120 cases, was too slow and I stopped it, so its larger range of distances and targets is not covered.

## Not done
The Python suite, clippy, the doc gate, `run-gates.sh`, the full fast sets, the `topo` and `sweep` test suites, other ε values, the two new `geom-core` and scripted-loop unit rows, and any repeat of the lane's eight mutants.

## Deviations
- The PR discloses that an instance leaves out what stands beside the product. It is not an improvement: finding 1.
- It discloses that other verbs state 1 by hand. Fine today, but no row is scheduled to catch the next question.
- Nothing silent found.
