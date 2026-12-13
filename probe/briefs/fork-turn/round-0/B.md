## For Ev

**Recommendation (likely).** "What turned at this node" is two questions, and the tree should hold one comparison that answers both, computed once per node from the two runs' records:

- **Where the two builds part** — read along the *path*: the choices and the candidates handed to choices, in order. It is `Agree`, `Turned(choice)` (same predicate, other sign, after an identical path), or `Parted` (a mark, two different steps, or one path ending). This is today's `first_turn`, unchanged.
- **Which checks were answered otherwise on the stretch both runs built alike** — the checks (and checks' candidates) recorded before the path's first difference (all of them where the path agrees), compared in order: every check with the same predicate and the other sign is listed, until the two check sequences fall out of step (if they do, that parting is kept too).
- Beside both: the node's standing in each run.

One value, `NodeComparison { standing, path, checks: { turned, parted } }`, built by one function over a node's record, a failed node's included (`record_in`; `path_in` stops being a separate reading). Each reader is a projection of it and no reader walks records itself.

Terms: a *choice* steers what is built; a *check* is asked of what was built and can only make the node refuse; a *mark* records which candidates a pruning query handed on; a *parting* is a difference that is not one decision answered with the other sign.

**Premise check.** The readers disagree because they ask different things, and one of them answers its own question lossily:

- The resolver asks "why is this name gone". Only a choice can change what a node builds or names, so the path reading is the right one and it is right today in every case listed. A turned check can remove a name only by failing the node, and then the resolver never diagnoses a vanish: the read is `Indeterminate` with the node's standing (sure, `resolve_rungs`).
- The drive asks E6's question, "which decisions did this leaf answer with the other definite sign". Today it names **one** turn per node and prefers the whole-record first difference, so where a check turns and a choice turns later it names the check, which steered nothing, and drops the choice, where the leaf left the nominal's branch. That is the one place a reader is wrong for its own question (sure, `drive::turn_at`). PR 8455's differential already met it: two flips name `dihedral_sign` as a check "beside the choices that turned" only because those were at other nodes.
- The parity test asks a third thing, the certificate's: "are the two vectors equal". Its hand-written locator is not a reading of what turned at all.
- The record is not short of anything for the first five cases. For the sixth it is, and no reader can repair that (below).

**What each reader says, case by case (final state).**

| case | comparison | drive (leaf evidence) | resolver (vanished name) |
|---|---|---|---|
| choices agree, one check has the other sign, both build | path `Agree`; checks turned `[c]` | `FlipCrossing` naming `c` as a check (as today) | nothing at this node (as today) |
| a check turns, later a choice turns | path `Turned(x)`; checks turned `[c]` | `FlipCrossing` naming `c` **and** `x`, in record order (today: `c` only) | `PredicateFlip(x)` (as today) |
| decisions agree, a mark differs | path `Parted(Mark)` or checks parted | never asked: the vectors are equal, the leaf certifies (marks are not scalar-independent; `VerdictVector`'s doc) | `Diagnosis::Parted` naming the query, for a choice's mark; nothing for a check's (as today) |
| one record ends, the other goes on | path `Parted(Ended)`, or path `Agree` and checks parted | `Parted` at the node | nothing named; later rungs speak (as today) |
| node failed after a turned decision | the turn, standing `Ok→Failed` | `FlipCrossing` naming it with the standing (as today) | not asked; the public `FlipSet` now reports the turn where today it drops it |
| node failed after no turned decision | no turn, standing differs | bisected as a failure (as today) | not asked |

The parity test certifies by vector equality, which is E6's sentence, and names a listed difference through the same comparison the drive uses (the drive's own refusal rendering of the zero-width replay), so its list distinguishes a sign that turned at zero width from a parting. Its private `first_difference` goes.

Worked example, case two. Witness record: `c:Zero(check) x:+ y:+`; leaf: `c:Positive(check) x:− z:+`. Path: `x` turned `+→−`; everything after is not read. Checks before `x`: `c` turned `Zero→Positive`. Drive: both named. Resolver: `x`. Today's drive says only "`c` turned", which tells the user the leaf is refused over a check both runs passed.

**`Parted` should say what parted.** `RefusalReason::Parted { node, step }` holds a `step` with three documented meanings (a step along the whole record; the record's length where records agree and standings differ; 0 where one run holds no record). Final state: `Parted { node, standing, at }` with `at` one of: the path's parting, the checks' parting, standings alone, no record in one run. E6's signature line `Parted { node, step }` is reworded to match; that line and the no-flips clause came in through `[ev]` PR 7700 (commit `f7e30a54c1`, "the agreed answer after seven rounds"), so this is a change to text Ev agreed and waits for Ev. Nothing else in E6 changes: "where a decision is answered with the other definite sign it is `FlipCrossing`, that decision named" already covers naming every turned decision (sure on provenance; likely on the reword being wanted).

**The sixth case: a same-named skip.** One run logs `[p+, p−, …]`, the other `[p−, …]`, because an unmarked filter skipped a decision; it reads as `p` turned. I recommend **not** adding a subject to a decision. The record already has a subject channel: marks, placed among the decisions. The defect is a filter that steers without marking, and the fix is at that filter (the open row `hand-written-box-filters-steer-the-first-turn-unmarked`). A subject on the verdict would put pruning-dependent, scalar-dependent data into the certificate's vector, which E6's certificate deliberately excludes. Until those filters mark, a named turn means "a turn, provided no unmarked filter stood before it", in both readers. Consequence worth knowing: in the drive a misread turn is a `FlipCrossing`, which `drive::contained` counts as proof the boundary is real; a parting misread this way hides a kernel defect as refused mass (likely; I did not find an instance through a public door).

**Alternatives.**

- *One reading for all: the whole-record first difference.* Simple, and the two engines agree. Wrong for the resolver: it would report a turned check as why a name vanished, which a check cannot cause; and any check noise before a choice turn (a check one lane runs and the other does not) hides the choice. Rejected.
- *One reading for all: the path only.* Agrees everywhere, and contradicts E6: a leaf whose only difference is a turned check would have no named decision and become `Parted`, a "kernel defect", when a real margin changed sign. Rejected.
- *Keep two engines, document the difference.* Leaves the drive's dropped choice, `diff_verdicts` blind to failed nodes, and three walkers of one record kept in step by hand. Rejected.
- *Recommended: one comparison, two projections.* Reversible: the comparison is a pure function of two records and stores nothing.

Confidence: the two-question reading, sure; naming every turned check on the shared stretch rather than only the first, likely (a first-only projection is trivially derived if the list reads as noise); no subject on a decision, likely.

## For the orchestrator

- **Brief corrections.** (1) "Decisions agree and a mark differs" is not a case where the drive and resolver give rival answers: the drive never reaches `difference` there, because `certifying_vector` holds no marks and the leaf certifies. (2) "Node failed after none" is not a `Parted` in the drive: `classify_replay`'s failure arm settles a failed node only when `turn_at` reads a turn, otherwise `Bisect { Unsettled::Failed }`. (3) The resolver cannot reach a failed node's record through a vanish: `resolve_rungs` returns `Indeterminate` when the read's node has no value. I assumed poison propagation makes every path and upstream node usable whenever the read's node is; I did not check families (`NodeStanding::Members`), where some members may refuse while the family stands. If that is reachable, the path reading over `record_in` handles it without change.
- **Shape for the implementer.** `first_turn` stays as the path reading. The check reading is new: check decisions and check-role marks before the path's first difference, compared in order; same predicate and other sign appends to `turned` and continues; anything else sets `parted` and stops. `first_difference` (whole record) and the drive's two-step fallback then have no caller; the fallback's purpose (a choice turned past a check that parts) is the path reading itself. The failure arm's gate becomes "the comparison names a turned decision". `FlipSet`/`NodeVerdictDelta` should carry the comparison rather than `flip: Option<VerdictFlip>`; they are exported through `pncad` (`crates/pncad/tests/all.rs` lists them) and `pncad-py` renders reasons, so tags and stubs follow.
- **Tests that move.** `a_turned_decision_names_its_predicate_and_role` holds; `a_choice_turned_past_a_check_that_parts_is_named` holds by the path reading; a new row for case two (both named). The parity list's entries change spelling, not membership; entries such as `chart_singularity_nearer` against `chart_singularity_at_vertex` become check-sequence partings, the choice-role ones path partings, and some may now show an earlier mark as the step.
- **Not checked.** Whether a turned check can change which later checks are asked (the role's doc says a check "can only make the node refuse", which does not forbid it). The design tolerates it: the check sequences part there and reading stops. I therefore did not recommend treating "a check turn followed by misalignment" as proof of a skip, though under a stricter contract on checks it would detect most same-named skips of a check.
- **Off the question.** (a) The containment consequence of a misread turn (above) belongs on `the-two-lanes-decision-logs-differ-...` or the unmarked-filters row as a soundness note, if not already there; I read only the former's last section. (b) N5's "a parting of any other kind names nothing" in `resolve/mod.rs` was written by a doctail commit (`33a5693bb0`); I did not trace whether Ev ratified it, and I do not recommend changing it. (c) `Parted`'s reword touches ERROR-DESIGN E6's signature block, so it rides an `[ev]` PR.
- I read nothing on the briefs branch but the statement, and no other session's branch or report.
