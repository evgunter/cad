## For Ev

**Recommendation (likely).** Compute "what turned at this node, between two runs" once, in one function. The drive, the resolver and the parity test each take from it the part their question needs. The certificate stays as E6 has it: decisions compared exactly, marks not compared.

**What the comparison holds**, read over one record per node. A failed node keeps the record it made before failing; there is one way to get that record, and `path_in` goes.
- **The branch**: the first difference along the *choices* and the candidates their queries handed on. A choice can change what is built. The result is agreement, a choice answered with the other sign, or a parting (a mark, another predicate, or one record ending).
- **The checks**: read only over the stretch before the branch's first difference. A check can only make the node refuse, so on that stretch both runs asked the checks of the same partial build. List every check answered with the other sign, and stop where the two check sequences fall out of step, keeping that parting.
- **The standings**: each run's outcome (built, failed, poisoned, absent).

**What each reader says:**

| case | drive (a refused leaf's evidence) | resolver (why a name vanished) |
|---|---|---|
| choices agree, one check has the other sign, both build | `FlipCrossing` naming the check, role Check (as today) | nothing at this node (as today) |
| a check turns, a choice turns later | `FlipCrossing` naming the **choice first**, then the check (today: the check alone) | the choice (as today) |
| decisions agree, a mark differs | leaf certifies; the certificate holds no marks (as today) | `Parted` at that query, for a choice's mark (as today) |
| one record ends, the other goes on | `Parted` | nothing named; later rungs speak |
| failed after a turned decision | `FlipCrossing` naming it, standing built→failed | the turn is now visible to the resolver (today it is dropped) |
| failed after no turn | bisect (as today) | standing only |

The parity test reports the same comparison instead of a first difference it finds its own way.

**`Parted` says what parted, not a bare `step`.** Today `step` means three different things: a step along the whole record; the record's length; or 0 when one run holds no record. Final state: `Parted { node, standing, at }`, where `at` is one of:
- the branch's parting (and which kind),
- the checks' parting,
- the standings alone,
- no record in one run.

**The same-named skip** (one run logs `[p+, p−, …]`, the other `[p−, …]`). Repair it at the filter that skips without leaving a mark: the open row on hand-written box filters. Do not add a subject to each decision. Reading two runs position by position is sound exactly when every branch that changes what is enumerated leaves a mark.

**Ratified text.** One line changes: E6's signature `Parted { node, step }` becomes the shape above. That text came in through your PR 7700, so it waits for you. E6's no-flips clause ("that decision named") already covers naming the choice and the checks, and stays word for word.

**Confidence:**
- sure: the drive is wrong today when a check turns and a choice turns later; the resolver reads choices only.
- likely: listing every turned check on the shared stretch rather than only the first; the `Parted` reword.
- reversible: the comparison is a pure function of two records and stores nothing.

## For the orchestrator

1. **Check, then a choice: moved.** I said the choice alone. Both other reports name the choice and the check, and they are right: the check is a decision answered otherwise on a build both runs share, and E6 asks for the decision named. I keep one thing: the choice goes first, because it is why the builds differ. B orders by position in the record; that is a small difference.
2. **Where checks are read: moved.** I read checks only where every choice agrees. B and C read them over the stretch before the branch's first difference, which is strictly more general and keeps my reason (on that stretch the build is shared). I take B's "every turned check until the sequences fall out of step" over C's "the first only": each one is true evidence, and C's form can be derived from B's.
3. **Marks in the certificate: withdrawn.** I checked my own example. `sweep/src/blend/reach.rs` marks `sure`, `sure_below` and `fine` with `mark_outcome`. Each compares an interval bound against `escalate`, so its outcome depends on the box width by construction. What each steers is which readings are taken next (metering, subdivision, which arm a witness classifier reads). Where that changes what is built, the decisions that follow differ, and the certificate already refuses. Comparing the marks would instead refuse leaves whose build is the same, only because a wider box needed more looking: B's argument, and it holds. I found no branch that changes the build and is recorded only as a mark. If one is ever found, the repair is to log it as a choice, not to compare marks.
4. **`Parted`: adopted B's** "say what parted". My first report did not address this.
5. **Ratified sentences:** I drop my proposed order sentence in E6: with every turned decision named, "that decision named" covers it, and the order belongs in `FlipEvidence`'s docs. The `Parted` signature line is the only change, as B says.

**Checked in the other reports:**
- B, `resolve_rungs` returns `Indeterminate` when the read's node is not built: true (`new.eval.built(node)` then `Indeterminate { standing }`).
- C's caveat stands beside it: a discriminator partner, or an ancestor present only in the old document, can have failed while the name's own node is live. The resolver should still read failed nodes' records.
- C, `lanes_at_the_nominal` returns only the two vectors, with no marks and no evaluations, so the test cannot call the shared comparison until it returns the evaluations: true. This is a test-support change.
- B, the two flips in PR 8455 that name a check sat at other nodes than the choices: I cannot confirm it. The PR body says only "beside the choices that turned". My own first report leaned on that line as evidence the check-then-choice case occurs, and the body does not support that either. Neither claim is shown.

**Still stands from my first report:**
- The parity test's own first difference should go.
- The `vdiff` doc claim "a node logs the same passes at every scalar" is false; still to file.
- `VerdictVector::of` gives a failed node an empty row while `record_in` keeps its partial record. C makes the same point; it is harmless to the gate and should read `record_in`.
