ROUND 2: what a bound on work belongs to

**I agree with the final state (likely).** The text does not hold as written: its definition of a question also fits an operation. Answers 1, 2 and 3 each need a correction, and answer 4 is "no". I hold no split on the outcome. One thing must be shown to Ev openly: PR 7101 is a precedent against us as well as for us (last section).

## The text: what breaks, and the words

1. **"What is asked once and answered by one value or one verdict" fits what it should exclude.** This was my definition, and it is wrong.
   - A shell is asked once and answered by one body. The check of a body at rest is asked once and answered by one verdict, "however many faces it reads".
   - Read literally, "its parts share its cap" then orders the pool per operation that we reject.
   - `[tolerance.recourse]` (i) also already uses "question" to define a decision.
   - What tells them apart is the search. The volume refines its widest face next, and the embedding walk has one frontier over all face pairs. A shell and the check at rest have no such search; they ask several.
2. **"Whether one of them is reached"** reads as "a cap was reached", which has a meaning two paragraphs up.
3. **"Its own share"** suggests a division of something common. Say "its own cap".
4. **"A cap bounds no wait" is literally false**, and answer 4 leans on the opposite. A cap does bound its own question.
5. **The sentence on stopping needs a *Not yet* beside it** (`CLAUDE.md`, "Working style"). The rule sends every wait to a stop that nothing inside an operation hears. The marker in Cancelation is not beside this rule.

Proposed:

> **A cap belongs to one question**, and is there so that no question runs forever. A question is one search and the one thing that it settles, however many walks it takes and faces it reads: a wall's offset fit, a body's volume, a body's embedding. An operation asks many, and so does the check of a body at rest. The parts of a question share its cap, so whether one of them is settled may depend on what the others spent, and what it is settled as never does. Two questions share none, so a refusal is about what it names, and a question that cannot be answered gives up at its own cap. **No cap says how long an operation may take.** How long is too long is for whoever waits to say, by stopping the run (Cancelation). *Not yet* inside one operation: `work/doctail/a-long-operation-reports-no-progress-and-cannot-be-cancelled.md`. Today's means: each cap is a constant of its own question, times one work factor, which the call states and the document does not record.

That row is P2 because "nobody is known to need more yet". `[failure]` would now rest on it, so its band should be looked at again.

## The four answers

**1. What is handed down: yes, `WorkAllowance` by value now, on one condition that the answer dropped.** B's result holds only if nothing *kept* holds the value that is handed down.
- Today that value is itself stored and compared: in `Evaluation`, `PriorSeat::refused_at`, `coincide/kept.rs` and the part store, through `refusals_hold_at`. Answer 3 would add memo keys. None of these can hold a borrowed stop.
- So make the rule now: what is kept, compared or hashed holds the *factor*, and the allowance is only passed. With that, waiting loses nothing I can find.
- Two small additions to "only structs write a lifetime" (language rules, not compiled):
  - a function that returns an allowance or an `Allowed` and borrows nothing must write one too;
  - `RanOut` holds an `Allowed` and lives in stored refusals, so `Allowed<'a>` means `RanOut` must stop holding one. Its fields are private, so that stays inside `work.rs`.
- I would still not start the wall image's 750 signatures on the factor alone. The reason is not touching them twice. It is that nothing yet shows a caller meeting those caps. Do the ruling sweep now. The image waits for that evidence or for the stop's weighing.

**2. Depths: yes to the tracker, not `[failure]`.** `[failure]` already lets "how fine it reads" stand beside a cap. The rule's words need two corrections.
- **"Halvings" names two things.** Halvings made *in all* add up, and the factor suits them (`Budget::implied_by_halvings`). Only a *depth* multiplies out: `PAIR_BOUNDARY_DEPTH`, `patch_halvings`, `ROW_DEPTH`.
- **"Becomes the count that it implies" gives no cap.** Depth 40 implies about 2 × 10¹² pieces for each root, and `bisect.rs` says the implied count "never binds first". Say instead: *a depth is a bound on fineness, whose spending is the kernel's limit and offers no factor; the cap beside it is a count with a size of its own.* `PAIR_BOUNDARY_PIECES` is that already.
- C's `+⌈log₂ f⌉` fits a full tree. It is wrong for a walk that follows one branch, whose work is linear in depth.

**3. Kept refusals: the rule is right about refusals and wrong about answers.** Neither half of it ("the factor joins the key, or only answers are kept") is enough.
- **"Only answers are kept" makes a refusal depend on the thread.** `geom_brep::memo` lives for the thread. An answer made in a run at 4 would serve a later run at 1 on a thread that has it, while another thread refuses. The crew decides which thread a node gets. A prior evaluation may do this, because the caller passes it in; a thread's memo is nobody's input.
- **Either half loses the need.** A hit that returns a bare answer reports a need of 1, so `needed_work_factor()` would depend on what was memoized.
- **The rule:** *what is kept holds its need with its answer. A kept refusal serves only the factor it was made at (`refusals_hold_at` says why). A kept answer serves any run where the store is the run's input, and elsewhere only a run whose factor is at least its need.* C's `Answered` is the right shape for this.
- A live site to name in the row: `Replay::gate` in `finish.rs` keeps one gate run "keyed by the value alone", on the ground that the tolerance has one value in a process. A factor has many.

**4. Is a sum of caps enough for a caller who cannot stop a run? No.**
- **It is not linear in anything the caller sees.** Face pairs grow with the square of the faces. Searches also nest: where the outer one goes on after an inner one ran out, their caps multiply, and a factor f multiplies both, giving f².
- **Seconds show it.** One closed row measured an embedding ask at about 0.3 s a split, because each split ran an inner refinement that nothing counted. At that price 65,536 pairs would take over five hours (my extrapolation; those asks refused earlier, at a depth).
- **What is owed is not a pool.** It is two things:
  - *The stop, heard inside an operation.* A script can then set it by a timer: `evaluate` already runs with the interpreter's lock released and takes a `CancelToken`. A stopped run is no evaluation, so the clock touches no verdict.
  - *A tracker rule for nesting:* a question that goes on after an inner search ran out charges that search's work to its own cap.
- If someone needs the *same* stopping place on every machine, the form is B's answer 5, a counted budget that ends the run unfinished. The member budget is that already, sized so that "a run nobody can cancel answers in about a minute". So "nothing pools for a run" needs the words "as a refusal". I would not build another until someone asks.

## What moved in my position

- **`Work<'a>` now → `WorkAllowance` now**, on B's compiled result and the condition above.
- **"A hopeless question drains the pool" is withdrawn as an argument against a pool.** A cap of the pool's size on that question costs the same. It argues against large bounds of any kind. B's step replaces it.
- **Depth leaves my ratified text**, since `[failure]` already allows for it.
- **My definition of a question**, as above.
- **My rule that construction loops are handed nothing** holds for the factor only. A stop has to reach them, as in B's `fixed`.

## What is wrong in the other reports

- **B: "no shared pool: `sure`" is too strong.** The step (caps of P answer whatever a pool of P answers) is sound for one unit. But n caps of P allow n·P in total, and the total is what a pool is for. The step also proves too much: it argues equally against sharing among the *parts* of a question, which Ev chose.
- **B's worked pool spends the wrong bound.** `offset_fit_sample_cap` is the size of the largest single grid, a peak and not a spend, so four of them cannot make a pool. It should be `offset_fit_work`. The conclusion survives.
- **B: a cap "bounds neither the wait nor the body".** The embedding cap does bound the body; PR 7101's thread extrapolates 700 to 1,300 planar faces.
- **B's query on `draft.rs` against `shell.rs`** is no conflict under the wording above. Each makes separate `embedded` calls, and each call is one search.
- **C: "a pool changes no signature is false (sure)" is itself wrong.** A borrowed atomic count is `Copy`. For the same reason a borrowed stop does not cost `Copy`. The schedule hazard is real only for a pool that spans nodes, or for a reading that several nodes share.
- **C's text says a refusal never turns on "how the rest of the body is cut into faces".** That is false wherever parts share a cap, as in the embedding check.

## What Ev should be shown

On PR 7101 Ev was offered N per pair of faces, whose stated cost was "a body's total checking time has no cap", and chose N per body. That is this same trade one level down, and Ev took the bound on the total. The PR should say so and say why an operation differs:
- the parts of one search spend one unit toward one thing, and the search itself chooses where to spend next;
- an operation's questions have different units, separate answers and separate refusals, so their total is a number in no unit, and it does not track time.

If Ev finds that difference thin, a pool per operation is the coherent alternative. Nothing handed down now would stand in its way.

I read `origin/main` at `4a90593d2e1`. I built, compiled and changed nothing.
