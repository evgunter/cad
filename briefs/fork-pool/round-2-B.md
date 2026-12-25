ROUND 2: what a bound on work belongs to

## In short

**I agree with the final state (`likely`).** There is no split to show Ev on it. The text needs two changes of substance and one that CLAUDE.md asks for. The rule in answer 3 has a hole, which was in my own first report.

The case that breaks the text is on an unmerged branch, `embedgate/gate`. It bears on the text, on answer 2 and on answer 4:

- One body's embedding question took 13.7 GB in 11 minutes, inside its cap of 65,536 cell pairs, and the process was killed (`the-at-rest-gate-grows-without-bound-on-a-near-tangent-sliver`, that branch's `work/embedgate/`). With the log that grew fixed, it refuses after about 6 minutes.
- Each cell pair asks smaller searches, each with a cap of its own (an arc walk reads up to 4,096 pieces). They took about 2,000 decisions a pair, and the outer cap counted none of them.
- That branch's answer is `Budgets::max_decisions`: one cap for the question, which counts every decision taken beneath it.

So questions nest. The text and all three first reports treat them as a flat list.

## The text

**1. The definition lets a shell in (must change, `sure`).** "What is asked once and answered by one value or one verdict, however many faces it reads" is also true of `shell(body)`. It is asked once and answers with one body. By that sentence a pool per operation is one question's cap. What sets a question apart is that it is a search, and an operation builds on the answers to many.

**2. "Two questions share none" is false of nested ones (must change, `sure`).** An arc walk is asked once and answered by one verdict, so it is a question. On `embedgate/gate` it has its own cap and also counts against the embedding's.

**3. The stop is stated as present and is not built (must change).** CLAUDE.md wants *Not yet* beside the rule. The token is read only between nodes and family members. A direct call has no run to stop either: `import_step` takes no token.

**4. "So a refusal is about what it names" does not follow (should change).** Within one question, a refusal can name a part that spent nothing (`a-budget-spent-before-the-walk-names-the-first-pair-not-the-one-that-spent-it`). What follows is that no question is refused for another's work.

**5. "And no answer does" is false of an enclosure (should change).** `[failure]` says, a few lines up, that a larger cap may "narrow an enclosure". "Picks no answer" is true.

**6. "A cap bounds no wait" reads against "so that no question runs forever" (wording).** Say what it does not bound: how long an operation takes.

The text as I would put it:

> **A cap belongs to one question**, and is there so that no question runs forever. A question is one search, which refines until one value or one verdict settles, however many faces it reads. An operation is not one: it builds on the answers to many. The parts of a question share its cap, so whether one of them is reached may depend on what the others spent, and that picks no answer. A search that a question asks on its way may count against its cap, and have a cap of its own as well. Otherwise two questions share none, so none is refused for another's work, and one that cannot be answered gives up on its own share. **A cap does not say how long an operation may take.** That is for whoever waits to say, by stopping the call, and a stop refuses nothing (Cancelation). Today's means: each cap is a constant of its own question, times one work factor, which the call states and the document does not record. *Not yet:* a stop is heard only between nodes and family members (`work/doctail/a-long-operation-reports-no-progress-and-cannot-be-cancelled.md`).

If it must be shorter, cut "and one that cannot be answered gives up on its own share". Keep the sentence on nested searches, or the embedding gate's cap breaks this clause when it lands.

## The four answers

**1. What is handed down: agree, go on now (`likely`).** Three small things are lost by waiting, and none is a reason to stop:
- **My claim has an exception.** A free function that takes a reference, takes the allowance, and returns a borrow with no lifetime written stops compiling once the allowance has a lifetime. I compiled that case: E0106. A script found 35 functions on main that take the allowance, and none returns such a borrow.
- **Code written meanwhile may store or compare an allowance.** The next unit should take `PartialEq`, `Eq` and `Hash` off `WorkAllowance`, and compare and keep factors. Then the compiler holds the door open.
- **Loops bounded by construction get no allowance**, so a later stop has to touch them. That is right: a function should not take what it does not use.

I move to C's order, for A's reason. Do the ruling sweep now, and weigh the stop before the wall's image. The signatures would survive the other order. But doubling every cap gained very few answers in the tracker's runs, so the stop may be the better reason to thread those 750 at all.

**2. Depths: agree with the ruling, not yet with its words.** "A depth is a floor" is true only where a finer reading could not narrow the question. `[failure]` calls it a cap reached when refining still narrowed. A shallow depth relabelled as a floor would tell the caller that more work cannot help, which is false. I would write:
- A cap counts work that adds up. Halvings that each keep one piece add up. Halvings that keep both do not.
- A depth at or past what the scalar can resolve is a floor. Any other depth becomes the count that it implies.
- **Where a step asks searches of its own, the outer cap counts what they spend.** Without that, a factor of 2 doubles both the outer count and each inner one, so the worst case grows fourfold, and eightfold at three levels. It is the same fault as a depth, by another route.

A tracker row closes, and this rule outlives it. Its home is the doc of `geom_core::work::Cap`, with the tracker listing the sites.

**3. Kept refusals: the first half is right, and "or only answers are kept" is not enough (`likely`).** I proposed it, and I withdraw it. Say a run at factor 4 keeps an answer in a thread's memo, and a later run at 1 asks the same question. A thread that holds the answer gives it, and another refuses. What is refused then turns on the process's history or the thread schedule, which `[determinism]` forbids. The evaluator's `prior` differs because it is an argument of the call. The rule needs three parts:
- **A kept answer keeps its need, and is served only where the allowance covers it.** Without the need, `needed_work_factor()` also reports too little.
- **A kept refusal keeps its factor, and is served at that factor alone.**
- **A hit costs the question what a miss would.** Otherwise a question's spend, and so its refusal, depends on what was kept. The kernel follows this for decisions already: limb 2's memo says that a hit "skips no verdict, no escalation and no decision count", and a `⊔`'s kept gate relogs its decisions for each taker.

Putting the factor in the key always gives the first two, at the cost of some reuse. It does not give the third.

**4. The case for a pool: still no pool. A sum of caps keeps "never forever", and is not enough as a wait.**

Two limits on my own argument, which make the pool's case stronger than I put it:
- The arithmetic holds for questions that count one unit.
- Where an operation goes on after a refusal, n hopeless questions cost n caps, and a pool would cost one. The at-rest check keeps every finding, and each refused node is asked again at the next edit.

Even so, the caller who cannot stop a run wants a bound on time, and no count gives one: the tracker's step prices differ by hundreds of times between bodies. What is owed to them:
- **A unit whose price is bounded**, by counting nested work as above. Without it even one question's cap fails, as the sliver shows.
- **A stop that is heard inside an operation, and by a direct call.** Then a script sets a timer, the run ends unfinished, and the nodes that settled are kept. Killing the process loses them. The row for it is P2 because "nobody is known to need more yet". This caller is the one who does.
- **A true word about the factor.** The docs of `work_factor` should say that a run at 2 may take far more than twice as long. The twisted loft took 2 s to refuse at 1, and 400 s to build at 2.

Not owed: a counted bound on the whole run. If someone asks for one, it should end the run as the member budget does, and refuse nothing.

## What moved, and why

| Position in my first report | Now | Argument |
|---|---|---|
| Kept refusals: "only answers may be kept" | Withdrawn, for the three-part rule | A memo is no argument of the call |
| The total is "linear in the questions asked" | True only with nested searches counted | The sliver |
| "The signatures are the same under every answer" | True on main today, with one kind of exception | Compiled |
| Unit 6 need not wait for the stop | Holds for the ruling sweep. Weigh the stop before the wall's image | A's point on what a factor gains |
| "It must pick a common unit", against a pool | Weaker | Decisions are one on `embedgate/gate`. They do not price a fit or a certificate's rounds, which take none |

Unmoved: a cap per question, one factor, no pool, and the wait ended by a stop.

## What is wrong in the other two reports

**A:**
- "`WorkAllowance` cannot hold a stop, because evaluations store it and compare it by equality." They need to store and compare only the factor, so a second type is not needed.
- Rule 5 hands no `Work` to a construction bound. If the stop is to travel in `Work`, every such loop is deaf to it. Main has about 65 uses of `Allowed::fixed`.
- Rule 3 names the part that spent the most. That part may have been answered. The refusal should name what is undecided, and say what spent the cap where that is another part.

**C:**
- "'A pool changes what is in it and no signature' is false (sure)." A shared counter can be borrowed inside the value, as a stop can. The schedule objection is right for a pool across nodes. It does not reach a pool that one operation opens for itself, except in that operation's own parallel loops.
- The proposed clause says that a refusal turns "on nothing else the run did", nor on "what a cache served". PR 7101 decided otherwise for the embedding check: a reused answer costs nothing, and the refusal follows the route. The orchestrator's text rightly leaves this out.
- `Kept` stores a `WorkAllowance`, and limits only its refusals to the allowance that made them. That is the hole in answer 3, and storing the allowance would also shut out the stop.

## Checks

I read `origin/main` at `4a90593d2e` and `origin/embedgate/gate`, compiled one small file for the lifetime case, and ran one script over signatures. No workspace build, no test, nothing changed. The timings and counts are the tracker's. The hazard in answer 3 is reasoned from the contract of `geom_brep::memo`, and not shown by a run: today no factor reaches a memoized reading.
