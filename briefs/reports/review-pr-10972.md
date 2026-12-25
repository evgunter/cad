# Review: PR 10972 at 88be6e1cc

**Verdict: APPROVE-WITH-FIXES.** The mechanism works at every depth I ran. Four things to fix: the claim of completeness is too wide (1), the ASSEMBLY bullet settles what an open row asks (2), a comment states something false (3), and five one-line breaks left the PR's own row green in four cases (4; rows pushed).

Rows: branch `scalar/review-part-caps` (one commit on the frozen head; tests and `.config/nextest.toml` only).

## Findings

**1. MINOR, sure. One finding for each `capped()` node does not cover every silence that a larger factor ends.** DEMONSTRATED at the fit, BY-INSPECTION from there to the host.
- `OffsetFitError::IdleAtWall` answers `capped() == None` (`crates/geom-brep/src/offset_fit.rs`, `capped`), and more work can answer it. The tree pins that: `geom-brep` `a_cap_reached::a_fit_idle_at_its_cap_can_answer_at_a_larger_factor` refuses at 1 with `capped() == None` and fits at 2 (I read that row, and did not run it). `pncad.pyi`, `needed_work_factor`, says the same: "that refusal may name no factor".
- `cap_readings` (`checks/at_rest.rs`) skips such a node at `kind.capped()?`. A `⊔` over it is then silent in a host at 1 and can report its overlap at 2, which is the defect that the row describes.
- Three texts say otherwise: the doc of `cap_readings` ("a cap would otherwise turn a finding into silence"), the PR body's sweep ("one finding for each capped node covers them"), and the closed row, which says that the model's refusals beside the product are "a function of the document and move with no factor".
- I did not build a document whose shell is idle at its cap. The known fit is a megametre from the origin, so this is rare. It needs either a wider reading or a row that stays open. The note on ATREST's row should say that some of what is left does move with the factor.

**2. MINOR, likely. ASSEMBLY.md's new bullet decides something.** BY-INSPECTION. `[failure]` requires that the host not be silent. It does not say which nodes, or under which check. ATREST's open row `a-host-says-nothing-of-what-a-part-refuses-outside-its-product.md` lists exactly those two under "To decide": only a `⊔` that could not be evaluated, or every refused node ("which takes in an unfinished feature that nothing uses"), and a could-not-look finding or a report of its own. The bullet answers both for caps ("one for each such node"), and the PR's note there invites the other half to follow. The dispatcher should judge whether it waits for Ev. A bullet cut back to "is not known, and is said" would decide less.

**3. MINOR, sure. "A node with no output is a mate, and its placer holds the refusal that it repeats" is false.** DEMONSTRATED from the tree. `Node` has no mate arm: a mate is a `ConstraintKind` of a placement, which has an output. By `Node::outputs` (`crates/editor-core/src/node.rs`) the one node with none is `Assertion`. The PR body repeats it ("A mate has no output, so it is passed over"). So `doc.first_output(node)?` drops a capped assertion without a word. No assertion refusal is capped today, so nothing is lost yet, but the stated reason guards nothing. `NodeErrorKind::carried`'s older doc has the same picture, and is probably where it came from.

**4. MINOR, sure. The PR's row leaves four one-line breaks green.** DEMONSTRATED. Each was run against `what_a_cap_refused_beside_a_parts_product_is_said_through_every_host`, then against my rows:

| Mutant | PR's row | My rows |
|---|---|---|
| dropped at the second seam (`carried_at_rest` filtered) | red | red |
| `read` is the product's, not the refused node's | green | red |
| `PartRow::unspoken` for `own` (no kept words: "its node 403d…" for "its Shell 403d…") | green | red |
| `route.of` is the document in between | green | red |
| an instance refused at a cap is skipped (`NodeErrorKind::Part`) | green | red |

The first three greens are red in `a_caps_stop_two_seams_up_goes_with_its_factor`, the last in `a_part_refused_at_a_cap_inside_a_part_is_said_at_its_instance`.

**5. MINOR, sure. Where the refused node is an instance, the sentence does not say whose work ran out.** DEMONSTRATED (the refused-inside row). The host says: "document 87fd… through instance d96d… may have more to report: its Instance c911… is refused: the kernel's bound of 2304 samples ran out. Recourse: allow more work, with a work factor above 1". An instance fits nothing. The shell that ran out is one document further down, and neither it nor that document is named, though `carried_chain` has both. The recourse is right, so a reader can still act.

**6. NOTE, sure. A host is loud over a node that no finding comes off.** DEMONSTRATED by `a_lone_capped_node_is_said_and_nothing_takes_its_place`: two shells, no `⊔`. At 1 there is one finding, which the viewer ranks as a Warning. At 2 there are no at-rest findings. "May have more to report" is honest. The headline is not: "what reads a refused node is not checked", where nothing reads it. See 2 for whether it is wanted.

**7. NOTE, likely. Python gets no typed cap.** `AtRestEvidence` in Python has the word `cap_reached` and the prose. `EvaluationError.capped` gives a `ReachedCap` with `cap`, `spent` and `work_factor`. A script that retries on it must parse the sentence or remember its own factor. The type exists and the Rust value holds it.

## Claims

1. **Every report is covered by one finding for each capped node: falsified** as worded, by finding 1. For nodes where `capped()` is `Some`, held by reading: the overlaps, could-not-look rows and door rows are all read off `evaluation.stand(..).ok()`. A coincidence row whose proof runs out stays loud as unproven, so it is not silent. A family with one refused member is a failed node, and `capped()` reads through `MemberRefused`; no row holds that at the seam.
2. **Said once, in the right place: held.** Ran: two seams down, and one part by two routes (through another and directly), one finding. Two pins give two findings by `same_row` (by reading). An inner part refused at a cap is said once, at its instance, and the inner node is not said (finding 5).
3. **Not said where it should not be: partly.** A refusal that more work would not answer is excluded: `NotFinished::refusal` ranks a limit or a definite finding ahead of a cap (by reading). A helper that nothing reads is said (finding 6).
4. **At the need nothing is left: held.** Ran: at 2 the overlap and no cap. A run at 2 over a run at 1, two seams up, gives the same findings in the same order as a fresh run at 2. A host at 1 with a `CapReached` standing has a need of 1, by the documented rule that the need is of answers alone.
5. **Whatever stores rows holds it: held where run.** The part store re-enters a part that refused anything at another allowance, nested parts included (`Refusals::refused_any`), and the run at 2 over 1 shows it. **Not settled:** a dual run bound to a record refuses with `RecordRefused`, whose `capped()` is `None`, so its carried findings lack the row that the record has. I found no caller that reports a dual's findings (unsure). Drives and the editor's revision were not run.
6. **What a person reads: mostly held.** At one level and two it names the document, the route, the node, "may have more to report" and the lever. Three levels not run, nor Python's text. The lost assertion: no worse than the author says for an overlap, by reading. The same loss also makes a coincidence row loud, and that takes the host's severity, so with that check at `error` a cap can turn a pass into a refusal. That is loud, so `[failure]` allows it, but neither the PR nor the row says so.
7. **The bullet decides nothing new: doubtful** (finding 2).
8. **Every match on `AtRestEvidence`: held**, by grep. It refuses at no severity, nothing quiets it, and the viewer counts it as "could not look". The exhaustive matches are extended.
9. **The rows pin it: falsified** for the four mutants in finding 4. The one named in the brief, dropped at the second seam, is red.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 is under Deviations. The two that matter most are first.

- **Q4/Q5, sure.** Several texts still say that a census is behind every could-not-look finding. The whole sentence opens "the census could not look: … its Shell … is refused", where none ran. The viewer's badge says "finding(s) the census could not look at". `CarriedAtRestFinding`'s doc opens "One pair a document BELOW this one could not look at", and `CheckEvidence::AtRest`'s "A pair the at-rest census could not look at". `NotGathered` had begun to stretch this. It is a class: grep `could not look`.
- **Q5, sure.** `census` on `CarriedAtRestFinding` now holds a refused node's output. `py/assembly.rs` says so, and the stub for the same getter (`pncad.pyi`, `def census`) does not. The two copies of one doc have parted within this PR.
- **Q7, likely.** `CapReached` is a public arm of `AtRestEvidence` that "only an instance holds, as `Carried`". Convention keeps that, not the type, so `own_readings` could return one. `CarriedAtRestFinding::say` then special-cases it, which suggests that it is not the same kind of thing as its neighbours.
- **Q7, likely.** The headline names neither the node nor the cap, only a general remark followed by the recourse. Two capped parts read alike but for the instance.
- **Q1, likely.** `cap_readings` checks `NodeStanding::Failed` and then asks `node_error`, which answers for poisoned nodes too. The two halves of one question are asked at two doors.
- **Q2, sure.** `check_payload.rs` and `py/assembly.rs` each gained a doc line well past the width of those around it.
- **Q3, unsure.** In the PR's row, `sentence.contains(..)` pins two fragments, which is why a sentence that loses the node's kind stays green.

## Executed

Everything at the default ε, on the frozen head.
- `cargo test -p editor-core --test all --no-run`, then these, all pass on the clean source: the PR's row, `every_check_evidence_arm_has_a_row`, and my three (197 s, 13 s and 46 s, beside each other).
- Five mutants, switched by an environment variable in one build. That code is not on the branch.
- `cargo clippy -p editor-core --test all -- -D warnings` clean with my rows; `work.py lint` ok.

**Not executed:** the base (its behaviour is taken from the row's table), `pncad-py`, the viewer, other ε, the wider suites, the author's three mutants.

## Deviations

- One finding for each refused node, not for each `⊔` (disclosed): sound for the reason given, but it is the choice in finding 2.
- The quieting link is missing (disclosed, "by reading, no row"): it owes a scheduled follow-up. The closed row is the only place that has it.
- The mate remark (disclosed as "no row holds that"): wrong, finding 3.
- Silent: the class in finding 1.
