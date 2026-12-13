## For Ev

**Recommendation (likely).** Hold one comparison of a node's two records, computed once, and let each reader take the part its question needs. The certificate stays as it is: exact equality of decisions, without marks.

Terms: a *choice* steers what is built; a *check* is asked of what was built and can only make the node refuse; a *mark* records which candidates a pruning query handed on, or how an unlogged shortcut test answered; a *parting* is a difference that is not one decision answered with the other sign.

The comparison has three parts, read from one record per node (a failed node keeps its record up to the failure):
- **branch**: the first difference along the choices and the choices' marks. A choice answered with the other sign, a parting, or agreement.
- **checks**: the first difference along the checks and the checks' marks, read only over the stretch before the branch's first difference (the whole record where the branch agrees). Both runs asked those checks of the same partial build, so they line up.
- **standings**: each run's outcome for the node.

What each reader says:
- **The drive** (a refused leaf's evidence) names the branch's choice if one turned, then the check if one turned, each with its role. If neither turned the leaf is `Parted`.
- **The resolver** (why a name vanished) reads the branch only. A check cannot change what is built or named.
- **The parity test** passes on equal decision vectors, which is E6's sentence, and names a listed difference through the same comparison.

| case | drive | resolver |
|---|---|---|
| choices agree, one check has the other sign | `FlipCrossing`, the check (as today) | nothing at this node (as today) |
| a check turns, a choice turns later | the choice, then the check (today: the check only) | the choice (as today) |
| decisions agree, a mark differs | certifies (as today) | parting at the query, for a choice's mark (as today) |
| one record ends, the other goes on | `Parted` | nothing named (as today) |
| node failed after a turned decision | `FlipCrossing` naming it, standing built→failed (as today) | the turned choice if one turned; else the standing |
| node failed, nothing turned | bisected as a failure (as today) | the standing |

Worked example: witness `[a+ choice, r+ check, b− choice, …]`, leaf `[a+, r−, b+, …]`. Today the drive names `r` alone, a check both runs passed. Recommended: `b`, where the leaf left the witness's branch, then `r`. The resolver names `b`.

**Marks stay out of the certificate (likely).** One report proposes comparing marks too, because a marked shortcut test (the blend's thresholds) steers what follows. I checked the tree. Those tests are one-sided "certainly clear by the margin" tests on a lower bound (`sweep::blend::reach::sure`). Over a leaf's box the bound is wider than at the witness's point, so the test answers differently on leaves that go on to decide exactly what the witness decided. Comparing marks would refuse those leaves as `Parted`, which E6 calls a kernel defect. E6 already rules on this: a reader that tries sufficient readings in turn "owns its attempts", and "the recorded answer is all the reader hands its caller". A mark is the route; the certificate compares answers. If some marked test does change what is built with every decision equal, that test is a decision and must be logged as one, where a straddling interval escalates and the leaf bisects. That would be a defect at that test whatever is decided here. I found none proven; the places to audit are the blend's three-way readings (`surgery::strip_reading`, `settle`). (unsure that none exists)

**The same-named skip.** One run logs `[p+, p−, …]`, the other `[p−, …]`, because an unmarked filter skipped a decision; it reads as `p` turned. No subject field on decisions: the fix is at the filter, which must mark (open row `hand-written-box-filters-steer-the-first-turn-unmarked`). Until then a misread turn is a `FlipCrossing`, which `drive::contained` counts as proof the boundary is real.

**Ratified text: one line.** `RefusalReason::Parted { node, step }` holds a `step` with three documented meanings. It should carry what parted: the branch's parting, the checks' parting, standings alone, or no record in one run. E6's signature line `Parted { node, step }` is reworded to match. That line came in through `[ev]` PR 7700 (agent-drafted, agreed by Ev), so it waits for Ev and is separable from the rest. The no-flips clause stays word for word.

Confidence: one comparison with two parts, sure. Drive names choice then check, likely. Marks out of the certificate, likely. `Parted` carrying what parted, likely.

## For the orchestrator

Your reading of mine is right except point 4 is mine alone, and on point 1 I have moved (below).

1. **Check then choice.** Now: the choice, then the first check that differs on the shared stretch (C's position). Moved by two things. C's ordering: with the choice first, the drive's first named decision is the one the resolver names, which is the row's complaint. And my "every turned check" is answered by my own type: a `Turn` carries predicate, signs and role and no subject, so five turned `dihedral_sign` checks would be five indistinguishable entries. A's "choice alone" I do not take: the check is a decision answered with the other definite sign, E6 says such a decision is named, and it alone would refuse the leaf.
2. **The checks' part.** Over the stretch before the branch's first difference, first difference only (`checks` has the same type as `branch`). A's "only where the choices agree throughout" does not hold together with A's own table: a node that fails on a turned check has a shorter choice path, so its branch is `Parted(Ended)`, not `Agree`, and A's `checks` would be absent exactly where A's table names the check.
3. **Marks and the certificate.** Out, as above. Checked: `mark_outcome` has seven kinds of caller: `nary.rs` `HULLS_MEET` and `ops.rs` `WALK_PAIRS_BOXES` (box prunes) and the blend's `sure`/`sure_below`/`fine`. `sure`'s own doc says "a marked one that turned out not to steer costs only a step on the path", so marks are deliberately over-inclusive, which is fine for naming and wrong for a gate. PR 8455 measured `bool_glue_pairs` handing on other candidates over a leaf's box than at the witness's point. A's sentence that the drive "certifies a leaf whose marks differ" is true and intended (`VerdictVector`'s doc). I could not prove no marked test changes the build with equal decisions; if the audit finds one, the repair is "log it as a decision", and it should be filed as its own row.
4. **`Parted`.** What parted, not `step`. Stands; neither report argues for the three-meaning integer, and C's composite rule for `step` adds a fourth reading order. Separable.
5. **Ratified text.** Only E6's `Parted { node, step }` line. I would not add A's sentence ("a check, only where every choice agrees"): it writes point 1's wrong answer into E6. A's point 3 would change E6's "verdict vector matching" and contradict the "owns its attempts" sentences.

Agreed from the others and missing from mine: `VerdictVector::of` should read the one record so a failed row is not empty (A, C; I confirmed `of` reads `NodeResult::verdicts`). `lanes_at_the_nominal` must return the evaluations, not vectors, for the test to call the comparison (C). C's point that a discriminator partner or an old-document ancestor can have failed answers my unchecked assumption that the resolver never meets a failed node; the comparison over one record handles it.

Checked and found false or unsupported: A's parity-test question "are the records equal, marks included" is not E6's rule, which is about the vector. A's doc claim about `diff_verdicts` ("a node logs the same passes at every scalar" is false) I did not check.
