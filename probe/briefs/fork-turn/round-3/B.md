## For Ev

**Recommendation (likely).** Compare a node's two records once, in one function, and have the drive, the resolver and the parity test each read the part its question needs. The certificate stays as E6 has it: decisions compared exactly, marks not compared.

Terms: a *choice* is a decision whose other answer can change what the node builds; a *check* is asked of what was built and can only make the node refuse; a *mark* records which candidates a pruning query handed on, or how an unlogged shortcut test answered; a *parting* is a difference that is not one decision answered with the other sign.

**What the comparison holds**, over one record per node (a failed node keeps what it recorded before failing):
- **The branch**: the first difference along the choices and the choices' marks. Agreement, a choice answered with the other sign, or a parting (a mark, two different steps, one record ending).
- **The checks**: the first difference along the checks and the checks' marks, read over the stretch before the branch's first difference (the whole record where the branch agrees). Same shape as the branch, and the same rule: read to the first difference and no further.
- **The standings**: each run's outcome for the node.

**What each reader says.**

| case | drive (a refused leaf's evidence) | resolver (why a name vanished) |
|---|---|---|
| choices agree, a check has the other sign | `FlipCrossing` naming the check (as today) | nothing at this node (as today) |
| a check turns, a choice turns later | the choice, then the check (today: the check alone) | the choice (as today) |
| decisions agree, a mark differs | certifies (as today) | parting at the query, for a choice's mark (as today) |
| one record ends, the other goes on | `Parted` | nothing named (as today) |
| node failed after a turned decision | `FlipCrossing` naming it, standing built→failed (as today) | the turned choice, if one turned (today it is dropped) |
| node failed, nothing turned | bisected as a failure (as today) | the standing |

The parity test passes on equal decision vectors, which is E6's rule, and names a listed difference through the same comparison.

Worked example: witness `[a+ choice, r+ check, b− choice, …]`, leaf `[a+, r−, b+, …]`. Today the drive names `r` alone, a check both runs passed. Recommended: `b`, where the leaf left the witness's branch, then `r`. The resolver names `b`.

**Why only the first check that differs.** To name a decision as turned is to say both runs asked the same question and got opposite answers. That is known only when everything before it is identical. A check cannot change what is built, but it can change which checks come next. The body validator and the inside/outside ray reader both run as checks, and both read one answer to decide what to ask next: a ray that meets a corner is set aside and another ray is cast, asking the same-named questions of another aim. After one check turns, the later entries of the two runs can be different questions under one name, and naming them as turned would be false. (sure)

**Marks stay out of the certificate (likely).** The marked shortcut tests (the blend's "certainly clear" thresholds) answer differently over a leaf's box than at the witness's point while every decision agrees, so comparing them would refuse sound leaves as `Parted`, which E6 calls a kernel defect. If a marked test is found to change what is built with every decision equal, it is a decision and is logged as one. None is known.

**The same-named skip.** One run logs `[p+, p−, …]`, the other `[p−, …]`, because an unmarked filter skipped a decision; it reads as `p` turned. No subject field on decisions: the filter must mark (open row `hand-written-box-filters-steer-the-first-turn-unmarked`). Until then a misread turn is a `FlipCrossing`, which `drive::contained` counts as proof the boundary is real.

**Ratified text: one line.** `RefusalReason::Parted { node, step }` holds a `step` with three meanings. It becomes `Parted { node, at }`, `at` being the branch's parting, the checks' parting, the standings alone (carrying both), or no record in one run. E6's signature line is reworded to match; it came in through `[ev]` PR 7700 (agent-drafted, agreed by Ev), so it waits for Ev. The no-flips clause stays word for word.

Confidence: one comparison in these three parts, sure. Choice then check, likely. First check only, sure. `Parted` saying what parted, likely. Reversible throughout: the comparison is a pure function of two records and stores nothing.

## For the orchestrator

**I move to "the first check difference only", plainly, and my round-2 argument was wrong.** I wrote that later checks rest on "the same contract the branch already rests on". They do not. The branch rests on a check not steering the *build*, which `Role::Check` promises. A list of later checks rests on a check not steering *later checks*, which nothing promises and the tree contradicts.

1. **After a check turns, are the following checks the same questions?** Not always, and no rule readable from the record says when. Code read:
   - `topo/src/side_reader.rs`: `cast_aims` runs under `k_stats::checking` (line 582) and climbs a ladder of aimed rays (`climb`): `Aimed::Side` answers, `Aimed::SetAside` passes to the next face's ray, `Aimed::Pair` is kept in band. Which arm a ray takes comes from its own decisions. A ray whose crossing reads another sign is set aside and the next ray logs the same predicate names about another aim. After the rays, a `volume` reading runs under `checking` only where no ray read (line 586).
   - `topo/src/validate.rs` `AtRestBody::validate` and `validate_assembled` (lines 11860, 11910) and `topo/src/finish.rs` `validate_closed` (562, 740, 762): the whole of the geometric validation runs inside one `checking` scope. Every ladder and three-way classification inside it routes on its own signs.
   - `checking`'s doc: "a decision taken inside a check only feeds that check". That licenses exactly this.
   Not traced: each routing site inside `validate_geometric_certified`; the side reader alone settles the question.
2. **What naming a later entry claims, and is it true?** It claims the same question was answered with the other sign. In the ray ladder it is false: witness `[hit+, cross+, hit+, cross−]` (two queries, one ray each), leaf `[hit+, cross0, hit+, cross+, …]` (first query's ray set aside, second ray cast). The first difference, `cross +→0`, is true. Position 3 reads `cross −→+`, which compares the witness's second query with the leaf's second ray of the first query. Same name, same role, no parting detected. A's "each distinct (predicate, from, to) once" inherits this: it dedups entries that may each be false.
3. **What the checks' part holds:** the first difference, same type as the branch. The drive names the branch's choice if one turned, then the check if the checks' first difference is a turn.

Also answered, of mine: "only a continued walk sees a later parting, the trace of a same-named skip". After a turned check the sequences can fall out of step legitimately, so that parting signals nothing.

**`Parted` and the standing: I move to C's `Parted { node, at }`**, standings inside the arms that have them. A failed node with no turn bisects before `difference` is reached, so at a `Parted` node the standings differ only in the "standings alone" and "no record" arms; a separate field would repeat them. (likely; I did not enumerate every standing pair that reaches `difference`.)

**For the implementer, one consequence worth a row.** E6 says a reader that tries sufficient readings "owns its attempts" and leaves no step for them. The side reader's rays leave steps today (PR 8455 names the solid rays as outside the reader door). Until they do not, even a first check difference inside a ladder names an attempt, not an answer; that is the reader-door row's to close, not this fork's.

Checked in the other replies: C's reading of `checking`'s doc is accurate (quoted above). A's statement "a check steers nothing: either the node refuses or the build goes on unchanged" is true of the build and does not give what A draws from it about the checks that follow. Nothing else found false.
