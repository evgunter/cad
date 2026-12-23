ROUND 2 B: a-reached-cap

Read at origin/main 4385e6c46. No code was run; every claim is from reading.

**Terms.** *Cap*: a bound on work, which decides only whether there is an answer. *Floor*: the size below which finer work reads nothing new. *Stall*: the bound stopped improving. *Setting*: a number that shapes the answer. *Factor*: the run's one multiplier on every cap.

## What moved me

1. **A is right on loops with no floor.** I had the counter report a reached cap wherever it ran dry. A loop with no floor cannot tell "more work would help" from "no work ever will", so it must not promise the first.
2. **A is right that a refusal already definite stays the decision's own.** If the value reached certainly lies on the refused side, no work changes it. `[tolerance.recourse]` (iv) already says so.
3. **My "an argument of the call, never read ambiently" is answered, by the code and not by A.** `k_stats::checking` already holds a per-call fact in a scope, and `par_map` hands it to the workers. The factor can travel the same way, with no signature changed.
4. **My "key a stored refusal by the limit" is answered.** An ordinary evaluation reuses only a prior's *values* (`eval_any` takes `NodeResult::value`). A drive's store does serve refusals, but only within one drive, where the factor is fixed.
5. **I missed most of question 4.** The image is not the only place where a cap picks the answer. I now find three more.

Not moved: the factor does not belong beside ε.

## The seven questions

**1. A loop with no floor yet: A's answer.** (`sure`)
- *For a reading in the band*, "allow more work" is false. The person doubles the work, waits, and gets the same refusal, each time.
- *For sound but complex input*, today's "loosen the tolerance, as a last resort; may be a kernel bug" is false.
- Today's words are the lesser fault: they are hedged, and they send nobody round a loop. So the ending stays until the loop has a floor. Its lead sentence can already say that the work ran out, as limb 2's `HullStop::Work` does.
- **The type enforces it.** The door that can report a reached cap takes the floor as a required argument, or runs the stall rule. A walk without either gets the old `Exhausted`, and a tracker row. One such walk is `carrier_touch::parting`: where the bend has no finite bound it "sets no floor, and the walk runs to its budget".

**2. Where the factor is stated: an option of the public call, held in a scope.** (`likely`)

| Place | Signatures | When a person raises it |
|---|---|---|
| Beside ε, in its once-set lock | none | restart the process and rebuild everything |
| An argument all the way down | thousands: about 1,250 `band: Band` parameters in `geom-brep`, 1,900 in `topo` | the next call |
| Inside `Band` | none | the next call, but `Band` then means two things and stops comparing equal |
| **A scope opened at the public door** | one option per door | the next call |

- ε is named in every signature because every answer depends on it. No answer depends on the factor, so that reason does not carry over.
- **The cost is honest to state**: whether a call answers now depends on something its signature does not show. Two things contain it. Only the counter's constructor can read the scope, so no kernel code can branch on the factor. The refusal carries the amount allowed, so a scope that was not handed on shows up as the default amount, never as a wrong answer.
- `EvalOptions` gets the field, next to `member_budget`, which likewise "enters no key". A direct kernel caller opens the scope itself, or runs at 1.
- **On raising it:** every node that has a value is kept. Failed nodes, and those poisoned below them, run again. A question that never reached its cap costs nothing more.
- *To check in that unit* (`unsure`): whether a part's carried row (it has a `refused` list) keeps an old refusal, and whether a kept value's verdict record must equal a fresh run's. The record can list a different route.

**3. The document: leave it out.** (`likely`)
- Whoever opens the file sees every node that needed no extra work, and one refusal naming the question, the limit in force and the recourse. Nodes below it are poisoned. A script reads the same as data, and can raise the factor and call again.
- **That is right.** The work is paid for by the opener's machine, so a file must not be able to demand it. No body ever differs, only whether there is one.
- The real loss is that the author is not told. The evaluation (not the file) can report the factor its answers needed, since the counter knows. That is a later unit.

**4. The invariant does not hold today.** Raising a cap can change an answer here (paths `sure`; none run, and I have no input that shows it):

| Site | What a spent bound starts |
|---|---|
| `carrier_image` | a second build, with breaks where the path lands on a side |
| `ssi/refine.rs`, on limb 2's `HullStop::Work` | a refit on more samples, so another carrier |
| `ssi/ends.rs::branches` | any refused Hermite candidate, this one included, goes to the march |
| `pair_section/spline_implicit.rs`, on `Declined::Budget` | the whole reading. More cells may find `InBand` instead, which refuses, so more work can even turn an *answer into a refusal* |

**The rule: a bound whose spending starts another construction is a setting, and the factor does not touch it.**
- Limb 2's hull work is then "how long to try this carrier before refining it", which is what it does. Nothing that builds today is lost, and the last bound in the chain is the cap that refuses.
- The image can take my first-round fix instead: put the breaks in whenever the path lands on a side.
- **A verdict is different.** Where every rung that can answer gives the same answer (`Answering::Any`), a later rung may answer past a capped one. Where the order chooses (`Answering::First`), the ladder refuses at the capped rung.
- **A weaker but sound value is fine only if its reader can turn it into a refusal**, never into another construction. `curve_pair/span.rs`'s near run and `RUN_BUDGET` need that check.
- **The test, which is A's:** run the suites with every cap doubled and halved, and compare the bits of whatever answers at both. It also finds the sites that I missed.

**5. Rank: first, now `likely`.** Two reasons, one of them new.
- "No way through yet" is false while a rung might still answer.
- With floors required, a capped rung really was still paying. Allowing more work also changes nothing in the model, unlike moving geometry or tightening ε. It is the cheapest true recourse, so it is offered first.
- Rungs with no floor stand where they stand today. Reversible: log it.

**6. What was reached: yes, in the question's own refusal, not in the token.** (`sure`)
- The token holds the limit's name, its unit and the amount allowed.
- The question's refusal holds what was reached as its own kind of reading: a bracket (`BracketBudget`'s `separation`), a best bound (`WallReached`'s `best`), a face pair. Where there is none it says nothing.
- There is no shared "progress" field, because progress has no meaning common to all of these.

**7. The words.** *Means* marks a detail, the current means.

`[loud-failure]`, a new bullet:
> - **a question still open when its allowed work ran out** gets a typed refusal that names the limit. It says nothing against the input.

`[failure]`, replacing "Every traversal is bounded":
> **Every traversal is bounded: never a hang.** A question that refines returns what it reached and why it stopped: its floor, where finer work reads nothing new, or its cap, the bound on its work. Where both end a round, the floor speaks. Raising a cap may turn a refusal into an answer. It never changes an answer or takes one away, so a number that does either is part of the construction and not a cap. A refinement with no floor does not claim that more work would help. Today a cap is a constant in its question's own unit, named on its design page, times one factor for the run.

*Means:* the last sentence.

`[failure.taxonomy]`, row 6 (a new number, so the old ones keep their meaning):
> | 6 | Reachable by input, **undecided within the work allowed** | typed error, standing `Refusal::Capped` |

*Means:* the standing's name.

`[tolerance.recourse]`, a new bullet:
> - *Allow more work*: where a cap ended a refinement that was still paying. It may answer, and it gives up nothing that the run asked for.

`[tolerance.measure]`: "each state a fixed constant" gains ", times the run's factor". *Means:* all of it.

## The plan

**Unit 1: the class, the factor, and the offset fit.** I chose the offset fit because it already has every part:
- Its stall is a separate arm and speaks first.
- Its refusal carries what was reached.
- Both its walls only stop the loop, so more work continues the same rounds.
- Its words are wrong today. `validate.rs::classify_offset_fit` gives `WallReached` the standing `InBand`, though no band decided it.

It touches:
- `geom_core`: the counter, the token, `Refusal::Capped`, its ending and rank, and the scope that `par_map` carries.
- `EvalOptions` and Python's `evaluate`: the factor, a whole number, at least 1.
- `offset_fit.rs` and `classify_offset_fit`. The refusal offers *allow more work*, or *split the face*.
- Not `SeedOverCap`, which refuses the first grid before any round. A budget should not refuse a first reading, so it gets its own row.
- The texts above, with a *Not yet* beside `[failure]` that links the census row.
- Rows showing that it refuses at 1, answers at a larger factor, and gives the same bits at both where 1 already answers.

**Later units**, each right by itself:
2. The ×2 and ×½ comparison, as a test run. It comes first because it says which sites unit 3 must cover.
3. The four sites of question 4: make each bound a setting, or remove the switch.
4. Split the bounds that mix a floor with a cap: `carrier_image::capped`, `ruling.rs::spent_on`, the `Resolution` arms.
5. Give each piece walk a floor. It then moves to the new standing.
6. The remaining sites by census, on top of the typed-standing row. Then a gate: no counted loop outside the counter.
7. The evaluation reports the factor that its answers needed.

**If Ev rules against one point, what unit 1 undoes:**

| Ruling | Undone |
|---|---|
| No setting yet | the option and the scope. The recourse line goes too, leaving *split the face* |
| A setting per cap | the scope holds a table instead of a number. The sites stay |
| The factor beside ε | the scope and the option. The counter reads the lock. The sites stay |
| The factor in the document | nothing. The document's value is passed to the same option |
| A cap may change an answer | the invariant's sentence, and unit 3. The class stays |
| No class of its own | the standing, the ending and row 6. The counter stays |

## Final state

A reached cap means that the kernel stopped while more work was still paying, and it says nothing against the input. One counter can report it, and only for a loop that has a floor or a stall rule. The refusal names the limit and the amount allowed, carries what was reached in the question's own terms, ranks first among kept refusals, and offers *allow more work*. The amount is each question's own constant times one factor, given to the public call, held for that call, read only by the counter, and absent from the document. Raising it recomputes only what failed. A bound whose spending starts another construction is a setting, and the factor leaves it alone. The class lands with the offset fit. The four sites where a bound picks the answer today come before their bounds are treated as caps.

## Left for Ev

1. When the kernel gives up only because it ran out of allowed work, may allowing more ever give a *different* shape, or only a shape where there was none? (Recommend: only a shape where there was none.)
2. Is there one "work harder" setting for the whole run, rather than one per kind of search? (Recommend one.)
3. If a model needs that setting raised to build, should the file say so? Or does whoever opens it see a refusal that tells them to raise it? (Recommend the refusal: a file should not be able to make someone else's machine work harder unasked.)

To log, not ask: names, rank, the scope, the row number, the choice of first unit.

**Defects seen, not filed:** the `WallReached` standing above, and the four sites of question 4.
