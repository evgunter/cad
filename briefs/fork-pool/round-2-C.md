ROUND 2: what a bound on work belongs to

**I agree with the final state.** I tried to break it and found four places where the text says more or less than is true, and one new argument that strengthens it. No split from me.

## The text: what I would change

**1. The definition of a question does not pick a level.**
- "What is asked once and answered by one value or one verdict" is also true of a shell: it is asked once and answers with one body. The next sentence then says an operation asks many questions.
- What separates the two is that a question is one refinement, which `[failure]` already says ("a kernel question that refines until it resolves"). The embedding check and a measurement are each one refining walk over many faces. A shell is a sequence of constructions.
- Words: "A question is one search that refines until one value or one verdict settles, however many faces it reads."

**2. Nesting is unsaid.**
- A measurement's face reading asks for a wall image, which has a cap of its own in another unit. Is that a "part" that shares, or a question that shares none?
- Words, added to the same sentence: "; a question asked within another is a question of its own."

**3. "Whether one of them is reached" is garbled.**
- Caps are reached; parts are not.
- Words: "whether a part is left undecided may depend on what the others spent, and no answer does."

**4. "A refusal is about what it names" is false inside a shared question.**
- `work/embedgate/a-budget-spent-before-the-walk-names-the-first-pair-not-the-one-that-spent-it.md`, which A and B both cite, is the counter-example.
- Words: "so a refusal is about the question it names".

**5. "A cap bounds no wait" sits oddly beside "so that no question runs forever".**
- `descent.rs` says the cumulative budget "bounds the wait" of its question.
- Words: "**A cap bounds one question's work, and no wait.**"

**6. "By stopping the run" is not yet true of the case that matters.**
- A started node finishes. Cancelation's own *Not yet* says so ("yield points inside one long operation").
- CLAUDE.md wants the gap marked beside the rule.
- Words: "(Cancelation, and its *Not yet*: an operation that has started does not stop)".

## A new argument against any pool across questions (likely)

- `geom-brep/src/memo.rs` is "a bounded thread-local memo of a pure function", whose entries outlive bodies and documents.
- So the work that a thread actually does for a question depends on what that thread ran before.
- Per-question counters are immune, because each counts its own logical steps (cells, rounds), which a hit below does not shorten.
- A pool in a common unit has to price what is done beneath those steps. A hit or a miss, which is the thread's history, would then reach a refusal. That breaks `[determinism]`.
- The same limit applies to parts sharing a cap: they may share only counts of the question's own steps.
- I read the memo's contract, not every counter.

## The four answers

**1. What is handed down: agree to go on now. This is a move from round 1.**
- I checked what B's result needs: the workspace lints do not deny elided lifetimes in paths, so `allowance: WorkAllowance` in a function or function-pointer type survives a later lifetime.
- One thing is lost by waiting unless a rule is set now: unit 6 will store and key the value.
  - Answer 3 itself says "the factor joins the key". If the key holds a `WorkAllowance`, with its `Eq` and `Hash`, a borrowed stop cannot join later.
  - The rule: what is stored, compared or keyed is the factor, as a value type of its own or as `NonZeroU32`. `WorkAllowance` is only handed down, and loses `Eq` and `Hash` now.
  - `EvalOptions`, `Stop`, the parts store and `refusals_hold_at` then hold the factor.
- With that rule, nothing is lost. A's `Work<'a>` now builds for a need that is not ratified.

**2. Depths: agree, to the tracker. One correction to the rule's words.**
- "A cap counts work that adds up" excludes `OFFSET_FIT_SAMPLE_CAP`. It is the size of one grid and does not add up, yet it is the cap that fires in A's and B's worked tables, and the factor rightly scales it.
- Better: "the factor multiplies a bound that is proportional to work: a cumulative count, or the size of one round's object. A depth is the logarithm of work: it is a floor, or becomes the count that it implies."

**3. Kept refusals: agree, to the tracker, with three additions.**
- **"Only answers are kept" must keep the answer's need with it.** Otherwise a hit under-reports `needed_work_factor`. Neither A nor B says this.
- **The key takes the factor, not the allowance** (answer 1).
- **A reading kept lazily in a value that several nodes read** (`OnceLock`s in `finish.rs`, `injective.rs`, `bound_side.rs`) is filled by whichever reader arrives first. Where the reader is a part of a shared question that charges "only for what this ask spends" (PR 7101), who pays must not be the schedule's choice. This is unchecked: I did not trace whether the embedding walk reads one.

**4. The pool at its strongest, and the caller who cannot stop.**
- **B's step is right arithmetic but is not the pool's strongest case.**
  - It compares a pool of P with caps of P each, whose worst totals are P and N·P.
  - A pool's advocate compares at equal totals, a pool of N·c against caps of c, and there the pool answers more.
  - What beats that case is A's point (a), that a hopeless question drains everything; that the refusal names the wrong question; and the memo argument above.
- **Is a sum of caps enough? Yes for "never a hang", which is all Ev has asked of caps** (PRs 8918 and 7101). It is not a limit that anyone can predict, and it should not be sold as one.
- **Every unattended caller does have a stop: it kills the process.** The rows on six-hour CI jobs show that this is what they use.
- **What they are owed is that the stop be graceful and inside the operation**: `Underway`, with settled nodes kept. A timer that raises the token is then the caller's three lines.
- **Nothing counted is owed.** If a deterministic total is ever asked for, B's answer 5 has the right shape: a run budget that ends in `Underway`, as `member_budget` does. But it is harder than B says. `member_budget` is charged at admission, before anything is built. Counted work is known only afterwards, so parallel nodes would have to settle in schedule order.

## What moved in my round 1

- **The stop before the 750 signatures: dropped**, on B's compiled result and the lint check, given the rule to store the factor.
- **"Decision" in `[tolerance.recourse]`'s sense: dropped for "question"**, defined by the refinement.
  - I had not read PRs 6102 and 7101.
  - Ev's per-body choice on 7101 lets pairs of faces that do nothing for each other share one cap, which "one story, one recourse" does not explain.
- **My proposed text is withdrawn.** It said a refusal never turns on "how the rest of the body is cut into faces". Inside a question over many faces that is false.
- **Held:** a pool cannot take the allowance's place for free. `Answered<T>` stays an optional convenience.

## What is wrong in the other reports

- **A, "reversible both ways, behind the opaque value", and B, "a pool could be borrowed the same way".** It would compile. But a shared count behind a `Copy` handle is a `Cell`, which is not `Sync`, or an atomic, whose draws follow the schedule in any parallel map. A stop can be borrowed safely because it is only read and everything after it is discarded. A pool cannot.
- **A's text, "never in a depth of halving … work that adds up"**: see answer 2. It also puts a tracker rule into `[failure]`, which the question file rightly keeps out.
- **B, `Allowed<'a>` carrying the stop.** `RanOut` holds an `Allowed`, and refusals hold a `RanOut` by value and are stored in evaluations. So the borrow has to live in `Counter` and be dropped at `ran_out`. A bound used without a counter (the sample cap) then does not see the stop. This is for the stop's own row.
- **B, the need "is 3 whatever … came from the cache".** That is true of the fit. It is not true of a shared question under PR 7101, where a reused part costs nothing, so the need follows the route. `WorkNeed`'s doc ("a function of the question's input") needs the same caveat when the factor reaches such a question.

I ran nothing. I read `origin/main` (`Cargo.toml` lints, DESIGN's Cancelation bullet, `memo.rs`) and the two reports.
