# Round 2 — designer B

## Position now

**The limit is on the operation, and its size is a multiple of the operation's own reading, with a constant as its least.** No question has a limit of its own by rule. Inner tries keep fixed bounds in their own steps, and the factor reaches the one amount only. Spending it ends the operation, and no layer may go on another way. Confidence: `likely` on the operation as the scope, `unsure` on the proportional size until the first number below is in.

Terms: **reading** is work whose amount the input fixes (each face read once), which all three of us meter and never refuse. **Searching** is everything past it. **Try** is an inner search whose spent bound sends the search around it another way.

## What moved me

- **C's plate.** A constant total refuses a model that is only large. My round-1 constant had no answer; the proportional size is my answer.
- **A's and C's premise on tries, which I checked.** `EXIT_PIECES`, `REGULARITY_CELLS` and `SSI_HULL_WORK` are marked `construction`, and `NEAR_CUTS` is a `cap` whose marker reads "its cells are read". My round-1 line that 106 constants become "one size and a few exceptions" was wrong: many are tries.
- **A's rule that nothing absorbs a spent limit, and A's least charge for each step.** I had neither. A pure `f64` loop can otherwise count nothing for ever; my hand charges were weaker.
- **Not moved:** C's "no total". Reasons under 1.

## 1. What has the limit

**The plate.** With a constant total, "allow more work" is true of it and gives up nothing, but it is the wrong thing to say: the kernel knows that nothing was hard. So the size should not be a constant.
- The operation may search for *k* times its own reading, and at least *C*: allowance = factor × max(*C*, *k* × reading).
- The plate's reading grows with its 600 holes, so its allowance does. A body is then refused for searching long *relative to its size*, which is a statement about hardness.
- This is `[tolerance.measure]`'s own form for a caller's budget ("a multiple of reading the measured surface once, which any answer costs"). Ev kept the kernel's questions on a constant "for now because it's easy" (PR 6102). The meter makes the reading's size available with no pricing pass.
- Where the constant floor binds and a large planar model still runs out, the refusal says so from its ledger: "no one search took more than 2%".

**Why not each question alone (C).** C grants A's sum, and C's own remedy is a limit a caller states on a whole run, in work. That is a total with no default, so a script that states none waits for the number of questions times a minute. "Each question ends" was already true before any of this.

**Why no cap on each question beside the total.** C's reason is that a hopeless question burns the whole amount. Telling a hopeless search from a slow one is the stall rule's job, and it gives a different refusal. A cap doing that job by a guess refuses answerable questions (the loft's fit, at 1.5 s).

**The principle, for `DESIGN.md`:** *a limit on work is on what a caller asked for, and it limits searching in proportion to reading. Nothing is refused for its size.* "Never a hang" is a promise to whoever waits, and they wait on an operation. `[tolerance.measure]` already has the second half for measurement.

## 2. May a layer absorb a spent limit?

**No.** If a layer could, the route taken would depend on the factor, and under a shared amount on what sibling questions had spent. "Whether, never which" would be back to an audit of every reader (15 constants are `unsettled` today).
- The spent amount is a value that can only be passed up, as the stop is. A's one handed-down value fits; `CancelToken` exists today only in `editor-core`, `pncad` and the viewer, not in the kernel crates.
- What a layer *may* absorb is a try's bound. That bound is in the try's own steps, fixed, read by no factor. Under the gate's own definition ("another value, route or representative is taken") it is `construction`, so it needs no new class.
- **Against C's "patience still reads the factor":** if the factor lengthens tries, what an operation spends changes with the factor, and nested tries multiply. `WorkNeed`'s contract ("a question that answers at one factor spends the same at every larger one") then fails, and a body could build at 1 and be refused at 2.

## 3. What an evaluation reuses

The store already has the rule that all three designs need: a stored row keeps its need and is served only where the allowance covers it, and a stored refusal holds at its own allowance (`serves` and `refusals_hold_at`, `editor-core/src/eval/parts.rs`). Under one amount the need is spent over allowance, the same shape.
- **A node whose operands came from the store** is charged the same as one whose operands were just built, on two conditions. A reading held on an operand's curve or surface is charged at what it cost from nothing, whether or not it is there. And what a finish carries from an operand (PR 7101's pair facts) is part of the stored body, not a side cache.
- **Could a refusal depend on it?** Only where one of those two fails. A's check is the right one: does a stored operand share its geometry as a fresh one does. Under C the same hazard exists per question; under A and mine per operation. No design is better placed.
- A wider scope than one operation would answer by what was stored. All three agree.

## 4. What a caller states

**One factor on one amount.** Someone refused can act on it: twice the factor is about twice the wait on that operation, and the refusal names the dearest search, so "split that face" is aimed. Under a factor on each question's cap the number is equally single, but it foretells no wait: the loft went from 1.5 s to 337 s on a factor of 2.

## Arguments against me

- **C: size and hardness cannot share one number.** Agreed, and they no longer do: size is the reading, hardness is searching over reading.
- **C: a total refuses with no hard question to name.** With a proportional size it rarely fires on size alone. Where it does, the ledger says that plainly.
- **C: `[tolerance.measure]` says cost never depends on the cut into faces.** A real tension for every metered design. Mine adds that the allowance moves with the cut too, in the same direction as the spend, which should offset it. Put it to Ev whatever the number.
- **A: a few questions with limits of their own keep the definition of "question" and the readers that absorb.** Conceded on the default: none. I keep only that one may be added, non-absorbable like the total, if a number shows a search wasting the rest.
- **A: a constant is simpler.** It is, by one constant. It is also the form Ev called provisional.

## Where my answer turns on a number

| Measurement | Outcome | Sends me to |
|---|---|---|
| Searching over reading, per operation that answers | within about 100 times across the tour, `sweep` and the loft, and not growing with face count | the proportional size; *k* set above the band |
| | wild, or reading near nothing on planar models while searching grows with faces | A's constant, generous, stated as a backstop (PR 7101), with the "only large" wording |
| Dearest question's share of its operation's searching | often above half | no question limits at all |
| | always small | still none by default; one may be added later at no cost in answers |
| The 8 questions that move | traced to an uncharged store and gone | the meter decides |
| | not traced to zero | the meter reports only, and steps keep deciding (my round-1 runner-up) |
| Charge-once at operation scope | within a few percent of work from nothing | operation scope, as A has it |
| | far over | question scope for the record of what is paid |
| Dearest questions a user could name | the top spenders are faces or pairs | the refusal names them |
| | they are inner searches | the refusal gives shares by kind, and no "split that face" |
| One body cut two ways | spend over allowance moves under about twice | note it on the design page |
| | more | Ev rules on `[tolerance.measure]`'s sentence first |

## Text for `[failure]`

> **Every operation ends: never a hang.** An operation reads what it is given, and then searches. Reading is work whose amount the input fixes; it is never refused, so nothing is refused for its size. Searching is limited: an operation may search for a stated multiple of its own reading, and at least a constant, times the call's work factor. Every search in it draws on that one amount.
>
> Work is counted where it is done, so that no search can leave out what it does, and never by a clock. What an operation is charged depends on its input alone: a result kept from before is charged once, at what it costs from nothing.
>
> When the amount is spent the operation ends, as it does when it is stopped, and nothing in it goes on another way. The refusal says which searches spent most. A search that had stopped narrowing says that instead, and names no limit.
>
> A search inside an operation may give up sooner, by a bound in its own steps, and be answered another way. That bound is part of the construction: no factor scales it.
>
> *Today's means:* one for an interval operation, two for a margin, at least one for each step of a search.

"A cap decides whether there is an answer, never which" stays as it is. "In its own unit", "each cap is a constant of its own question", and PR 11000's "two questions never share one" go.

## Not checked

- I ran nothing. Code read: the markers of the eight constants named above, `par_map`'s callers (`topo` has one, beside `editor-core` and `mesh`, so A's "not inside `topo`" is slightly off), `serves` in `eval/parts.rs`, and the headers of four `editor-core` tests on the factor and the stop.
- I did not confirm that the pair facts of PR 7101 are on main, or that a stored body carries them.
- The proportional size is argued and unmeasured. If reading turns out a poor measure of size, I hold A's form, not C's.
