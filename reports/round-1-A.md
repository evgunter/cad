# What a limit on work counts: designer report (A)

## Recommendation

**Give each operation one amount of allowed work. Count it in the arithmetic that its searches do, not in their own steps. Delete the caps that this replaces.** When the amount is gone, the operation ends with one typed refusal. The refusal says about how long that work is in time, and which searches spent most of it. The caller's factor multiplies this one number.

The answer to PR 11000 becomes **no**: questions of one operation share. Keep `[failure]`'s sentence that lets them share, and make sharing the rule.

- *Likely* overall. *Sure* that today's steps are the wrong count, and that "one unit, every cap set to the same time" is wrong as worded.
- The best rival is the same unit with one equal amount for each question (B below). It is defensible.
- **Before building:** nobody has measured what one *operation* spends in its searches. The size below is a guess until that is done.

**Why, in one paragraph.** A person waits on an operation, and an operation asks thousands of questions. A cap on each question therefore corresponds to nobody's wait, even if its unit is perfect. It also makes a poor backstop. In the twisted loft (0.6 turn, factor 2), one search is asked 1,472 times, and its whole cap at the dearest measured step is 83 minutes. Its caps together allow about 85 days. One amount for the operation can be generous to a hard question and still end the run.

## Terms

- **Operation**: one public call (a Boolean, a shell, a split), or one document node's evaluation.
- **Question**: one search that refines until a value or verdict settles. Questions ask questions; most of the 3.27 million measured sit inside another.
- **Interval operation**: one `+ − × ÷` (or the like) on certified brackets, about 24 ns on the measured machine.
- **Margin**: one test of a number against the tolerance, about two interval operations.
- **First reading**: what a search does once, before it refines. Its size is fixed by the input.
- **Kept result (memo)**: a value the kernel computed earlier and reuses, held by a thread or on a curve or surface.
- **Try**: an inner search with a small bound. When the bound is spent, the search around it goes on another way (it splits the pair, or reads the cells).

## Premise check

1. **"Set each cap to about the same time" cannot be right (sure).** Two unlike things are marked `cap` today.
   - *A bound whose spending refuses what was asked*, such as `CELLS` or `OFFSET_FIT_WORK`.
   - *A try.* `NEAR_CUTS` is 64 cuts, 6 µs at the median, asked 474,134 times. Its marker says "the set is not shown clear, and its cells are read". The markers of `LEAVES`, `WITHIN` and part of `part_distance.rs` say the like.
   - A try's bound is a tactic: how long to push here before splitting. At equal times, one try could eat the whole wait. Under one factor, nested caps multiply.
   - Of 101 `cap` markers in the five gated crates, about a third read as a try or a looser bound handed on. That is my reading of the marker texts, not a trace.
2. **The history problem is narrower than stated (likely).** The 28-fold and 2.2-fold overcharges come from charging a kept result at *every* read.
   - Charge it at its **first read within the operation** and they go. The measurement's "cold" run is in effect that rule for one question: `memo-modes.patch` empties the memos when an outermost question opens, and that question's later hits are free.
   - It counts 1.057 billion for the heaviest body, against 1.051 warm and 29.9 when charged every time. Over whole suites it is 0.3% (`sweep`) and 1% (`geom-brep` lib) above the work done.
3. **A count taken in the arithmetic alone does not guarantee an end (sure).** `f64` operators cannot be counted, so a loop wholly in `f64` could count nothing for ever. Each step of a search must also charge a fixed minimum.
4. **"Never which" is hand-kept today (sure).** Whoever reads a spent cap may absorb it and go on. That is why 15 constants are `unsettled`, why check 4 passes a body it ran out of work on, and why each cap must be followed "to its last reader". The unit does not cause this; a cap for each search does.

## The design

**What is counted.** Interval operations at 1, margins at 2, plus a fixed minimum for each step. Interval operations are tallied in `interval-transcendentals`; margins are already seen by `k_stats`.
- For questions of 0.1 s and more, interval operations alone foretell time to 1.5 to 2.8 (p90/p10). An amount measured in minutes needs no better.
- Leave out symbolic operations and allocations until a case needs them. They help mostly on small questions, and their weights are the least settled.

**What is charged: searching, never a first reading.** This generalises Ev's ruling on PR 9813: a reading always ends, and refusing it refuses a body for its size before anything is known.
- A search opens its account after its first reading. Each later step charges the tally since the last charge, so work inside a step, inner searches included, is billed once. A first reading inside another search's step is part of that step, and is charged.
- This settles most of `some-work-inside-the-searches-is-counted-by-no-cap` by rule. `structural_via`, `rederive`, and first hulls or images asked outside a search stay unbilled; inside a step they are billed with no hand-written charge. `chart_speeds` is still repeated work to remove.

**Kept results.** An entry holds what its computation counted (8 bytes). The operation charges it at its first read and remembers that it paid, whether or not the memo still held it. The count is then a function of the operation's inputs, and approximately the work done. An entry built from another entry may be charged twice, at most once per level of nesting.

**What is handed down.** One value takes the place of `WorkAllowance`: the limit, what is spent and by which search, which kept results are paid, and the run's `CancelToken`. The limit and the stop remain an argument, as `WorkAllowance`'s docs require ("never ambient"). Only the tally is per thread, as `k_stats`'s record is.
- Each step of a search makes one call that charges, checks the amount, and hears a stop. So the stop inside an operation (`a-long-operation-reports-no-progress-and-cannot-be-cancelled`) comes with it, and so does a crude progress figure.

**Running out ends the operation.** It is one error that every layer passes up and none may absorb, as a stop is. "A cap decides whether, never which" then follows from the control flow instead of an audit. The stall rule still speaks first: a search that has stopped narrowing says so, and names no cap.

**What stays a constant.** Bounds that are part of a construction; floors; and tries, under a class of their own in the gate. No factor reaches any of them. A try whose spending refuses with nothing around it to go on loses its bound and draws on the amount.

**Threads.** A parallel job gets the amount left when the map starts and counts for itself. The fold adds the counts in slot order and refuses at the first slot that passes the limit. No schedule reaches the outcome, and the waste is bounded. I found `par_map` only in `mesh` and `editor-core` source, not inside `topo` or `sweep` operations.

**The size.** Of the order of 10¹⁰, about 4 minutes on the measured machine, to be set from the measurement above.
- The dearest search known to run its cap out took 32 s. About half of the loft's 337 s is under a cap, so it might just build at factor 1.
- Tests that provoke a refusal need to state a smaller amount, or each runs for minutes. The factor is a whole number of at least 1, so they need a door for it.

**The refusal, as someone reads it:** "This shell used all its allowed work, about 4 minutes on an ordinary machine. Most went to fitting the offset of wall B (71%). Allow more work, or split that face." A factor of 4 means "search up to about four times as long on any one step of the model".

## PR 11000's four reasons, weighed again

| Reason against sharing | Now |
|---|---|
| Larger caps buy the same answers; a pool only adds a limit on the total | True, and the total is the thing worth limiting. With the same amount P for each question, an operation may run P times its number of questions. To bound the wait, P must be small, and then it refuses single hard questions |
| A total says nothing about the wait | Falls for searching. First readings stay outside, and they grow with the model |
| The refusal can name the wrong thing | Falls. With one unit, spending can be compared, so the refusal names the biggest spender and not whoever came last. This was not possible in unlike units |
| Unlike units | Falls |

- Ev's own answers lean this way: PR 10010 ("a shared pool is fine and may be better") and PR 7101 (one amount for a body, as "a 'don't make the program hang forever' backstop"). A document then searches at most its number of nodes times P, linear in what the user wrote, which is the test Ev applied on 7101.
- PR 11000 needed a paragraph to say what a question is, and its fork log says that the first wording fitted a whole shell. "Operation" needs no such definition.

**What sharing costs, honestly.**
- A hopeless question that never stalls takes the whole amount before it refuses, minutes where some refuse in seconds today. The stop inside an operation matters more for it.
- An operation with many moderately hard questions can refuse although each was within reach. Raising the factor answers it.
- Which question is refused depends on order. Ev accepts that, and the order is fixed.

## The alternatives as final states

- **A. One amount for each operation (recommended).** *Leaves possible:* a slow refusal; a long first reading on a huge file (Ev's choice on 9813). *Reversible:* yes. A smaller share for one search can be added inside it if one is found to waste the rest.
- **B. The same unit, one equal amount for each outermost question.** *Makes true:* one number, and a hopeless question ends sooner if the number is small. A refusal is about its question alone. *Leaves possible:* an operation with no useful bound; the definition of "question"; and every reader that can absorb a spent cap, with its audit. Choose this if a prompt refusal matters more than a bounded operation.
- **C. The new unit, with a tuned amount for each cap.** Loses to both: some 100 constants stay, and a new unit alone simplifies nothing.
- **D. Leave the counts alone.** Coherent as a bare "it ends" backstop. Caps rarely bind: doubling all of them gained 15 answers in about 580,000. It loses because the factor means nothing to its user, whole caps run from 6 µs to 41 minutes, and nested caps multiply.
- **E. Steps weighted by hand.** Free of history, but the volume search already does this, and its unit still varies 464-fold in first readings.
- **F. A clock.** Whether a document builds would depend on the machine (`[determinism]`).
- **G. No caps, only a stop.** Ev declined it on 2026-12-26.

## Ratified text to change

- **`[failure]`** (from PR 10010). "States one bound on its work, its cap, in its own unit" goes, as does "each cap is a constant of its own question". Proposed:
  > **An operation has one amount of allowed work, and every search in it draws on that.** The amount pays for searching: work whose size the input fixes is neither charged nor refused. It is counted in what the searches compute, so that it stands for time to about an order of magnitude, and never by a clock. A result kept from before is charged once in the operation, at what it first cost, so the count does not depend on what was asked earlier. When the amount is gone the operation ends, and nothing in it goes on another way. The refusal says which searches spent most. *Today's means:* interval operations and margins, each at a weight, and a least charge for each step.
- **Kept from PR 10010:** a stall is not a cap; a cap never picks an answer; the document does not record the factor. Its decision 3, "one factor that multiplies every cap", becomes "one factor on one amount".
- **`[tolerance.measure]`**, "the kernel's own questions each state a constant": they draw on the operation's amount. The constant was Ev's "for now because it's easy and we can change it later" (PR 6102). A caller's own measurement budget, and the free first reading, stay.
- **PR 9813 also promised** the same refinement to every question whatever the body's size. Under A a question gets what is left. Tell Ev this in plain words.
- **PR 7101's constant for a body** is absorbed. Carried facts still cost nothing.
- PR 11000's diff should not merge as written.

## Confidence and what I could not check

- *Sure:* premise points 1, 3 and 4; the counting rule ends every search.
- *Likely:* the unit is good enough for amounts in minutes; first-read charging removes the overcharge. It was measured for a question, not an operation.
- *Unsure:*
  - **The size**, until operations are measured.
  - **Unscaled tries.** Some refusals may then say "limit of the kernel" where a longer try would have answered. The census must look at each.
  - **Exact independence from history.** Eight questions moved by up to 0.09%, untraced, and `[determinism]` allows none. Trace them first. Check too that an operand taken from the evaluator's store shares its curves and surfaces as a freshly built one does, or the "once" can be charged twice.
  - **Memo thrash.** Work recomputed after a memo is cleared is not billed, so such a body runs longer than its count.
- Counting cost 0.6 to 8.3% on four tests, with allocations counted too; without them it should be less.

## For the orchestrator

- **Order of work:** (1) log, for each operation in the tour, `sweep` and the loft, the searching charged past first readings, and trace the eight questions; (2) build the tally, the first-read charge and the handed-down value; (3) move the refusing caps onto it and re-class the tries; (4) add the stop and the viewer's "allow more work", which then has one number to raise.
- `WorkNeed` (the least factor at which an answer holds) stays, and becomes simpler: an operation's spending over the amount.
- `KERNEL_QUESTION_WORK`'s calibration row closes with that constant, and the ladder rows of the cap census shrink.
- **Error in the brief:** "whether each question keeps a cap of its own, or the questions of one operation may draw on one shared amount" leaves out that many caps belong to no question a user could name. Tell Ev that first; it is what makes equal times for all caps wrong.
- **Assumed:** an operation that a public call runs inside itself (the check on finishing a body, say) draws on the outer call's amount.
- I ran nothing. Figures come from `stepcost/`, the tracker rows and the PRs. I did not open the earlier `briefs/fork-pool` reports, but PR 11000's body and its fork-log row, which I read, summarise them.
