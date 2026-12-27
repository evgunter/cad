# Round 2, designer A: what a limit on work counts

## Position now

**I move. The limit belongs to each question, one equal amount for all of them, counted in arithmetic. An operation gets no total that refuses.** (likely) So PR 11000's question 1 is *yes* in substance, with new text and for a new reason. I keep three parts of my first report:
- a spent limit passes up and is never absorbed;
- the factor reaches this one amount and nothing else;
- a question is defined by a rule, not by a list.

The final state:
- **Unit:** one for an interval operation, two for a margin (one test of a number against the tolerance), and at least one for each round of any search. That last charge is what makes a pure `f64` loop end.
- **A question is an outermost search.** A search is a loop whose length its input does not fix. One that runs inside another is part of that other, and its work is charged there.
- **Not charged:** work whose length the input fixes, when it is done outside a search or before its first refinement. This is Ev's PR 9813 ruling, stated generally.
- **A kept result** (a value stored by thread or on geometry and reused) is charged once in each question, at what it costs from nothing.
- **Inner tries and construction bounds** keep constants in their own steps, and no factor reaches them.
- **The wait** is the caller's, by a stop. Every round that charges its work also hears the stop.

## What moved me

1. **My own principle, applied in full.** I said that work fixed by the input should not be refused, because that refuses a body for its size. How many questions an operation asks is mostly fixed by the input too: so many walls, so many pairs that come near. A total refuses exactly that. I exempted the first readings and then refused their sum. C's plate shows it.
2. **My strongest number was wrong.** I set 1,472 searches at 83 minutes each, "about 85 days", against a cap on each question. But `FACE_PIECES` in `ssi/four.rs` (`face_walk`) runs inside the search for one section. Under C's design those searches share their section's one cap. The operation's worst case is then the number of outermost searches times about a minute.
3. **Ev's test on PR 7101** was that spending be linear in what the user wrote. That design meets it to the extent that point 1 holds.

What did not move me: that a hopeless question might burn a large total (minutes under either design), and that a refusal might name the wrong thing (one unit cures that everywhere).

## The four questions

**1. What has the limit.**
- *The plate.* 600 × 0.2 s is 2 minutes, so my 4-minute total builds it. At 1,500 holes the total refuses, and I have no good answer. "Allow more work" would be true there, but useless: the kernel worked for 4 minutes, threw the work away, and asked for a number to be raised so that it could do a 5-minute job. Nothing was learned about the model.
- *My sum.* With inner searches folded in, "each question ends" is worth a constant. It is the only thing that ends a search nobody can foretell, and it says which one.
- *A caution on C's plate.* The plate's embedding check is itself one question over all the faces, so it can still be refused for size. The first pass over near pairs is fixed by the input, so by the same principle it should not be charged. That changes what PR 7101's constant counts, so Ev should be told.
- *The principle:* **a limit belongs where the length of the work cannot be told from the input. How long a finite job may take is for whoever waits.**

**2. No layer may absorb a spent limit.** (sure that it is needed, likely on the form)
- If a layer goes on another way, the factor picks the way, and "never which" fails.
- Today it is allowed. `Rung::Capped` in `geom-core/src/ladder.rs` is kept while later readings may still answer. `link.rs` and `chord_join.rs` file `Refusal::Capped` together with `Limit`. Check 4 passes a body silently after running out.
- The form: running out returns the same kind of value as a stop, and it ends the operation. A check that lists findings may list it beside others, but may never turn it into an answer.
- Going on another way is legitimate for a try, because a try's bound is a constant that nobody can move. A ladder of readings is one question, and a reading that should give up early has a try's bound.
- This is where I differ from C. C lets the factor scale inner bounds that are marked `cap`. Then someone must show for each of about 100 that no reader picks by it, and 15 constants are marked `unsettled` on such points today. If the factor reaches one amount, that audit is not needed.
- The cost: a try may be too short, and the refusal then says "limit of the kernel". Where a try's spending leaves nothing around it to go on, it is not a try. It loses its bound and draws on the question's amount.

**3. What an evaluation reuses.**
- *A node served whole* costs nothing in all three designs.
- *An operand from the store* brings filled readings with it. Charging once, at the cost from nothing, makes the question's count the same as with a fresh operand. The scope changes nothing here.
- *Two holes, whichever design is taken:*
  - "Once" needs to know that two reads are of the same entry. If that goes by address, two equal curves pay twice where one shared curve pays once. The evaluator keys results by content, as the node's reads see it (`eval/store.rs`), and I found no sign that sharing is in the key. So identity should be the entry's content or its own number, or sharing must be shown to be the same by every route.
  - PR 7101's carried face-pair facts cost nothing by design, so there a refusal may follow the recipe's route. Ev accepted that. I did not trace whether a kept refusal can be served across two routes that gave equal numbers.
- *Already on main:* a node answered at factor 4 keeps its answer in a later run at 1 (`EvalOptions::allowance`). So whether a value is there already depends on history, in the harmless direction and by documented choice. Inside one thread's memo it must not: a kept answer should carry its need, as the tracker row says.

**4. What a caller states.** One factor on one amount that every question gets. A person who was refused can act on it: "Fitting the offset of wall B used its allowed work, about a minute. Allow more work, or split that face." At 4, any one question may take about four times as long. It does not foretell the operation's time, and the docs must say so. A factor on two sorts of limit (B) cannot be explained in one sentence.

## Answers to the others

**To B**
- *"Only an allowance on the thing the caller waits for makes the factor mean about this many times as long."* It would mean "up to". Even so, first readings, a third of the tour's measured time, stay outside it. The need is real, and a stop serves it without refusing anything.
- *"Allowances nest, so a pool is only a cap on an enclosing scope."* True of the mechanism, and a merit: a total can be added later without redesign. It does not show that a total is wanted.
- *"A question states a smaller one only where it earns its place."* That is two sorts of limit, and a judgement for each loop, for ever. Equal amounts need no such judgement.
- *PR 7101 as precedent for a total.* That was one check with one verdict, and it stays one question.
- *Settling parallel jobs in slot order, and gating every store of kept results.* Agreed.

**To C**
- *Definition.* "One thing that an operation asks and builds on" also fits a whole shell, which is the trap that PR 11000's fork log records. Use "outermost search".
- *Inner bounds that read the factor.* Disagreed, under question 2.
- *A minute as the size.* Take it from questions with their inner searches folded in, which are dearer than any row in `caps.md`. The loft's `FACE_PIECES` alone is 118 s over its wall pairs.
- *A limit on a whole run, counted in work, that leaves it unfinished and refuses nothing.* Agreed: it is the right form of a total, and it should wait until someone asks. It is nearest to Ev's wish, so mention it.

## Where a number decides

| Number | Outcome | Where it sends me |
|---|---|---|
| Work per operation, and the dearest question's share | Large sums made of small shares, growing with the model | Confirms this position |
| | The dearest question is most of nearly every operation | The two designs differ little in practice. I still hold this one, for the plate |
| | Large sums that do not grow with the model | Some loop that asks questions is itself a search. Make that loop the question. Only if no such loop can be found do I return to a total beside the cap |
| Dearest questions, inner searches folded in | Answers within about 4 × 10⁹ units (1.5 minutes) | One size, just above |
| | One kind far above the rest | A larger single size first, and separate sizes in the same unit only as a retreat |
| Charge-once in the question's scope | Same count with stores full and empty, and near the work done | Build it |
| | Far above the work done | Entries are built from entries: store each one's own cost and the entries it read |
| The 8 questions that still move | Traced to an uncharged store | Charge it, and gate all stores |
| | Untraced, or a cause that cannot be closed | Fall back to steps with resized caps. `[determinism]` outranks a meaningful unit |
| One body cut two ways | Within about 2 times | Accept it, and say in `[tolerance.measure]` that the kernel's own count may differ by each face's overhead |
| | More | The per-face part is mostly fixed by the input. Leave it uncharged before accepting the difference |

## Text for `[failure]`

> **A limit on work belongs where the length of the work cannot be told from its input.** Such work is a search: it refines until something settles. A **question** is a search that runs inside no other, with all that it asks on the way, and each question has one **cap** on its work. An operation is no question. How much it asks follows from the model, so it is not refused for its size, and nor is a first reading. How long it may take is for whoever waits to say, by stopping it, which refuses nothing.
>
> **Work is counted where it is done**, in one unit for every question, so that no search can leave out what it does and a cap stands for time to about an order of magnitude. The count depends on the question alone: a result kept from before is charged once in the question, as if worked out there.
>
> **A cap decides whether there is an answer, never which.** So a spent cap ends the operation, as a stop does, and nothing goes on another way because of it. A bound whose spending does send a search another way is part of the construction or a tactic inside a question. It is a constant in that search's own steps, and no factor reaches it.
>
> *Today's means:* one for an interval operation, two for a margin, at least one for each round; one constant for every question, times one factor, which the call states and the document does not record.

The paragraph on a stall ("Refining had stopped narrowing it") stays as it is. The sentence that questions may share a cap goes. Ev wrote that a pool "may be better", so the PR should say plainly that it was weighed again in the new unit, and lost to the plate.

## Confidence

- *Sure:* absorption must be forbidden; tries and construction bounds stay out of the unit; my 85-day figure does not count against this design.
- *Likely:* no total; one size; "outermost search" as the definition.
- *Unsure:* whether every loop that asks outermost questions is fixed by its input. I did not trace them. `Banked::closed_loops`, which tries later seeds, is the first to look at. If it is not fixed, it is itself the question.
- I ran nothing. I checked markers and signatures in the code, not every caller.
