## For Ev

**Recommendation (likely).** Compare a node's two records once, in one function, and have the drive, the resolver and the parity test each read the part its question needs. The certificate stays as E6 has it: decisions compared exactly, marks not compared.

Terms: a *choice* is a decision whose other answer can change what the node builds; a *check* is asked of what was built and can only make the node refuse; a *mark* records which candidates a pruning query handed on, or how an unlogged shortcut test answered; a *parting* is a difference that is not one decision answered with the other sign.

**What the comparison holds**, over one record per node (a failed node keeps what it recorded before failing):
- **The branch**: the first difference along the choices and the choices' marks. Agreement, a choice answered with the other sign, or a parting (a mark, two different steps, one record ending).
- **The checks**: read over the stretch before the branch's first difference (the whole record where the branch agrees). Every check answered with the other sign is listed, in order, until the two check sequences fall out of step; that parting is kept.
- **The standings**: each run's outcome for the node.

**What each reader says.**

| case | drive (a refused leaf's evidence) | resolver (why a name vanished) |
|---|---|---|
| choices agree, a check has the other sign | `FlipCrossing` naming the check (as today) | nothing at this node (as today) |
| a check turns, a choice turns later | the choice first, then the checks (today: the check alone) | the choice (as today) |
| decisions agree, a mark differs | certifies (as today) | parting at the query, for a choice's mark (as today) |
| one record ends, the other goes on | `Parted` | nothing named (as today) |
| node failed after a turned decision | `FlipCrossing` naming it, standing built→failed (as today) | the turned choice, if one turned (today it is dropped) |
| node failed, nothing turned | bisected as a failure (as today) | the standing |

The parity test passes on equal decision vectors, which is E6's rule, and names a listed difference through the same comparison.

Worked example: witness `[a+ choice, r+ check, b− choice, …]`, leaf `[a+, r−, b+, …]`. Today the drive names `r` alone, a check both runs passed. Recommended: `b`, where the leaf left the witness's branch, then `r`. The resolver names `b`.

**Why every turned check and not only the first.** The branch stops at its first difference for a reason: past a turned choice nothing lines up. Checks have no such reason. A check steers nothing, so after one turns the next is still asked of the same partial build, and the place to stop is where the sequences fall out of step. Nothing in the evidence tells two turned checks of one predicate apart, so the report should show them as a count; that is a matter of wording. Today only the printed refusal and tests read the list; `drive::contained` reads only that a flip was named. (likely)

**Marks stay out of the certificate (likely).** The marked shortcut tests (the blend's "certainly clear" thresholds) answer differently over a leaf's box than at the witness's point while every decision agrees, so comparing them would refuse sound leaves as `Parted`, which E6 calls a kernel defect. If a marked test is found to change what is built with every decision equal, it is a decision and is logged as one. None is known.

**The same-named skip.** One run logs `[p+, p−, …]`, the other `[p−, …]`, because an unmarked filter skipped a decision; it reads as `p` turned. No subject field on decisions: the filter must mark (open row `hand-written-box-filters-steer-the-first-turn-unmarked`). Until then a misread turn is a `FlipCrossing`, which `drive::contained` counts as proof the boundary is real.

**Ratified text: one line.** `RefusalReason::Parted { node, step }` holds a `step` with three meanings. It becomes `Parted { node, standing, at }`, `at` being the branch's parting, the checks' parting, the standings alone, or no record in one run. E6's signature line is reworded to match; it came in through `[ev]` PR 7700 (agent-drafted, agreed by Ev), so it waits for Ev. The no-flips clause stays word for word.

Confidence: one comparison in these three parts, sure. Choice first then checks, likely. Every turned check, likely. `Parted` saying what parted, likely. Reversible throughout: the comparison is a pure function of two records and stores nothing.

## For the orchestrator

Your summary of the agreed points reads mine correctly.

**The one point: I move back to every turned check until the sequences fall out of step.** My round-1 reason for first-only does not carry the conclusion. Answers to your questions, from the tree:

- *What readers do with the checks named.* Outside tests, `turns()` has one reader: `render_reason` in `drive.rs`, the goldened refusal text. `drive::contained` matches only the `FlipCrossing` variant. `range.rs` reads `standings()`, never the turns. So no program does anything with the second check that it cannot do with the first; only the printed evidence and tests see it.
- *Does anything distinguish two turned checks of one predicate at one node?* No. A `Turn::Verdict` is node, role, predicate and two signs. That was my round-1 reason, and it is an argument about rendering (print a count), not about what the comparison holds.
- *Is a later check still asked of the same partial build?* Yes, by `Role::Check`'s contract ("another sign can only make the node refuse"). That is the same contract the branch already rests on when it names a choice past a turned check. I had treated later checks as resting on something weaker; they do not. Where a turned check does change which checks follow, the sequences fall out of step and the list stops there.

What moved me: C's point that a cap of one per node is arbitrary, sharpened to this: the branch's cap is principled (alignment ends at a turned choice) and the checks have no such cap before their sequences part. And one thing first-only cannot do at all: a walk that stops at the first turned check never sees a parting after it. A check "turn" followed by the check sequences falling out of step is the only trace in the record of a same-named skip among checks (`[p+, p−, q]` against `[p−, q]`). I do not recommend the drive act on that now; a legitimate lane difference in which checks are run gives the same shape. But the kept parting is there for a later rule or a test, and first-only discards it.

Answered, of mine: "indistinguishable entries" (rendering). Stands, of mine: choice first; the stretch rule; `Parted` typed.

**`Parted` and the standing.** I hold `Parted { node, standing, at }` against `Parted { node, at }`, weakly. `FlipEvidence` carries standings and `range.rs` reads them to say what kind of difference a floor is; a `Parted` at a node that failed and one at a node that built are different things to tell a user, and only the "standings alone" arm of `at` would otherwise say which.

Checked in the other replies:
- A is right that PR 8455's body does not show my claim that the two check-naming flips sat at other nodes than the choices. It says only "beside the choices that turned". I withdraw that sentence; nothing in the recommendation rests on it.
- C's trace of `strip_reading` (Crossing errs, Inside logs a decision, Bound logs none) matches what I read of that function; I did not trace the callers.
- Not checked: A's claim that `diff_verdicts`'s doc sentence "a node logs the same passes at every scalar" is false.
