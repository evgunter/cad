## For Ev

**Recommendation (likely).** Compute "what turned at this node, between two runs" once, in one function. The drive, the resolver and the parity test each read the part of that answer they need. The certificate stays as E6 has it: decisions compared exactly, marks not compared.

Terms. A *choice* is a decision whose other answer can change what the node builds. A *check* is asked of what was built and can only make the node refuse. A *mark* records which candidates a pruning query handed on, or how an unlogged shortcut test answered. A *parting* is a difference that is not one decision answered with the other sign.

**What the comparison holds.** It reads one record per node; a failed node keeps what it recorded before failing. Every reader gets that record the same way.
- **The branch**: the first difference along the choices and the choices' marks. It is one of: agreement; a choice answered with the other sign; or a parting (a mark, two different steps, or one record ending).
- **The checks**: the first difference along the checks and the checks' marks, read over the stretch before the branch's first difference (the whole record where the branch agrees). Only the first difference: once one check has turned, the record no longer shows that the next checks are the same questions in both runs (see below).
- **The standings**: each run's outcome for the node.

**What each reader says.**

| case | drive (a refused leaf's evidence) | resolver (why a name vanished) |
|---|---|---|
| choices agree, a check has the other sign | `FlipCrossing`, the check (as today) | nothing at this node (as today) |
| a check turns, a choice turns later | the choice, then the check (today: the check alone) | the choice (as today) |
| decisions agree, a mark differs | certifies (as today) | parting at the query, for a choice's mark (as today) |
| one record ends, the other goes on | `Parted` | nothing named |
| failed after a turned decision | `FlipCrossing` naming it, standing built→failed | the turned choice (today dropped) |
| failed, nothing turned | bisected as a failure (as today) | the standing |

Worked example. The witness records `[a+ choice, r+ check, b− choice]` and the leaf records `[a+, r−, b+]`. Today the drive names `r` alone. Recommended: `b`, where the leaf left the witness's branch, then `r`. The resolver names `b`.

**Why the first check only.** A check cannot change what is built. It can change which checks are asked next. The side reader casts rays one after another, and every ray logs checks under the same predicate names. A ray whose pair reads in band hands on to the next ray; a ray that reads answers and stops the ladder. Suppose one run's ray turned from "in band" to "reads". That run asks no further rays, and its next check is the next reading's ray. The other run's next check is the second ray of the same reading. Both log `side_at_infinity_*`, so this looks like more turns, not like the sequences falling out of step. Naming an entry past the first difference claims "the same question, answered the other way". Only the first difference has an identical prefix behind it, so only the first difference makes that claim truthfully. The branch stops at its first difference for the same reason.

**`Parted` says what parted.** Today `step` carries three meanings. Final state: `Parted { node, standing, at }`, where `at` is one of:
- the branch's parting (with the query, for a mark);
- the checks' parting;
- the standings alone;
- no record in one run.

**Marks stay out of the certificate.** A marked test answers by box width, so comparing marks would refuse leaves that decide exactly what the witness decides. A marked test found to change the build while every decision is equal is a decision, and it should be logged as one.

**The same-named skip** (`[p+, p−, …]` against `[p−, …]`, where a filter skipped a decision without marking it): repair the filter (the open row on unmarked box filters). No decision gets a subject field.

**Ratified text: one line.** E6's signature `Parted { node, step }`, which came in through your `[ev]` PR 7700, so it waits for you. The no-flips clause stays word for word.

Confidence:
- sure: one comparison in these parts; the drive naming the choice first.
- likely: the first check only; the shape of `Parted`.
- Reversible: the comparison is a pure function of two records.

## For the orchestrator

**Code read.** `topo/src/side_reader.rs`:
- `side_at_infinity` runs `cast_aims` under `checking`, then the volume, also under `checking`. Its answer is logged after both, as a choice (`answered(SIDE, …)`).
- `cast_aims` climbs `Answering::Any` over aimed rays. `aimed_ray` gives `Side`, which answers and ends the climb, or `Pair`, which is `Rung::InBand`: kept, and the climb goes on to the next aim.
- The doc at `SIDE` says a ray's `side_at_infinity_order` sign "moves a ray between reading and refusing on that pair".
- The test helper `aimed()` in `pre_filter_tests` shows the rays' verdicts are on the node's log under shared `side_at_infinity*` names.

I did not trace `validate.rs`' two `checking` sites or `finish.rs`' `asked_again`. One counterexample settles question 1.

1. **Are the checks that follow the same questions in both runs?** Not always. They are the same only where no reader between the turned check and them branches its own later readings on that check's sign. The side reader's ladder does exactly that branching, and the record does not say which readers do. So a reader of two records cannot know.
2. **What naming an entry past the first claims.** It claims "this question was asked in both runs and answered with the other sign at the leaf". That is false in the ladder case. It pairs the witness's second ray with the leaf's next reading's ray: a same-named shift, which is case 6 inside the checks. The false entry tells the user to tighten a margin that never crossed zero. For the first difference the claim is true, because an identical prefix stands behind it.
3. **What the checks' part holds.** A `FirstTurn`, the same type as the branch. The drive names the choice first, then that check. My position is unchanged. Point 1 confirms the argument I gave in round 2.

**In the other replies.**
- A's sentence "a check steers nothing: either the node refuses, and the record ends there, or the build goes on unchanged" is true of the build and false of the check sequence. A's "which margins to tighten" rests on later entries being true, which they are not in general.
- B's sentence "where a turned check does change which checks follow, the sequences fall out of step and the list stops there" is false wherever predicate names repeat, and the rays repeat theirs by construction.
- A's de-duplication of (predicate, from, to) hides the repetition but does not make the deduplicated entry true.
- B's "first-only discards a later parting": B grants that the same shape arises legitimately, so the kept parting has no reading. I give it no weight.

**`Parted` and its standing.** I move to keeping `standing` as its own field. A's argument holds: a parting at the branch's end with built→failed is a different fact from the same parting with both built, and my form said so only in the "standings alone" arm.

**Off the question, for you to weigh.** E6 says "a reader that tries sufficient readings in turn owns its attempts: an attempt, abandoned or answering, leaves no step". The side reader tries rays in turn, and each ray leaves check verdicts on the node. Either the rays are not "attempts" in E6's sense, or the side reader departs from E6. If it departs, recording only the reader's answer would also make the later checks align. I did not trace E6's sentence to its PR.
