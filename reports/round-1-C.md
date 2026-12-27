# What a limit on work counts: designer's report

## Recommendation

**1. Count work where it is done, and put one cap on each question that an operation asks.** (likely)
- The unit is the kernel's basic arithmetic: one for each interval operation, two for each margin tested against ε, and at least one for each round of any search. A unit is about 24 ns of one 2.1 GHz thread.
- Every such question gets the same cap, one constant sized at about a minute, times the caller's factor. "Factor 4" then means "work up to about four times as long on any one question".

**2. The searches inside a question keep counting their own steps.** (sure) Their bounds are not limits on a wait. They say when to give up and try another way, and some of them pick the geometry. Their work counts against the question that they serve.

**3. A result kept from earlier is paid for once by each question that uses it, at what it costs to work out from nothing.** (likely) Without this, recommendation 1 breaks `[determinism]`. If Ev will not take on that rule, the fallback is alternative B below.

**4. Two questions still share nothing. The answer to PR 11000 stays yes, for partly new reasons.** (likely) The common unit does remove two of the four old reasons, and weakens a third. What decides it now is that a total for an operation refuses a model for its size, when no question in it was hard.

**Why, in one paragraph.** The purpose is "never a hang". Today a search says by hand what a step is and what it charges, and the two have come apart:
- the volume charges 0 for up to 2.1 s a face;
- 95% of the embedding walk's time is under no counter;
- one bound, if spent whole, is 83 minutes, while a fit is refused after 1.5 s and builds at factor 2.

A count taken in the arithmetic cannot miss work that uses that arithmetic.

## Terms

- **Question**: one thing an operation asks and builds on. Examples: a section of two surfaces, one wall's offset fit, a body's volume, a body's embedding. It may run many searches.
- **Search**: one loop that refines.
- **Patience**: the bound of a search inside a question, in that search's own steps.
- **Kept result**: a value stored by thread (`geom-brep/src/memo.rs`) or on a curve or surface, and reused.

## Corrections to the premise

1. **The "78 searches" are not 78 caps.** The gate `work-bound-says-what-it-is.sh` marks 106 constants `cap` and 136 `construction`. When a construction bound is spent, another route or value is taken, so its size is part of the shape.
   - At least three of the report's ten dearest are construction: `EXIT_PIECES`, `REGULARITY_CELLS` and `SSI_HULL_WORK`.
   - `[failure]` says that no factor reaches these. They must not move to the new unit either: a shape would then change when somebody makes the arithmetic faster.
2. **Many of the 106 never reach a user.** Their markers say "the pair is split or refused", "left to the cells", "another ray". `RING_PIECES` was asked 447,333 times and `NEAR_CUTS` 474,134. So the plan posted on PR 11000, each cap set to roughly the same time, is wrong for them: a minute of patience at such a place is no limit at all.
3. **A question is not the wait.** The twisted loft builds in 337 s at factor 2. `FACE_PIECES` took 118 s of that in 1,472 asks, none over 27 pieces. No unit makes a limit on one question foretell an operation's time.
4. **Dependence on history is narrower than it sounds.**
   - The extreme cases (0 against 14 million) are all `SSI_HULL_WORK`, which is construction and keeps its own steps.
   - Among the twenty heaviest `sweep` questions that read a certification memo, all of them whole embeddings, none moves by more than 1.7%.
   - It still has to be zero, but only at the level of a question.
5. **The 28-fold overcharge comes from charging every hit**, and not from charging as such (next section).

## The recommended final state

**Where things live**
- The interval backend counts its operations on the thread, and the one funnel for decisions (`k_stats`) counts margins. Nothing else charges by hand, except that a round counts at least one. That last rule is what makes a pure `f64` loop end.
- The limit is still handed down as an argument (`WorkAllowance`), as today. Only the count is the thread's.
- Opening a question notes the count, and its loops ask between rounds whether the cap is passed. A question asked inside another opens no cap of its own.
- In a parallel map, each job returns its count in its slot. The counts are added in slot order, and the cap is asked only after that, so no schedule decides a refusal.

**The rule for kept results**
- An entry stores what working it out counted, starting from nothing.
- A question adds that figure the first time it reads the entry, and nothing the second time.
- The record of what has been paid belongs to the question and not to the store, because a store may be emptied at a moment that depends on history. If an emptied entry is worked out again within one question, it is not charged again.
- The total is then a function of the question alone. It exceeds the work from nothing only where two kept results were built from a third.
- I derived this and it has not been measured. The measured variant charged every hit: 2.2 times the work over `sweep`, 28 times at worst (29.9 billion against 1.06 billion).

**Patience**
- It stays in the search's own steps and still reads the factor where it is marked `cap`. Where giving up inside is what leaves the question refused, the refusal names that bound as today.
- Scaling an inner bound no longer multiplies the worst case, since the question's cap holds all of it.

**What it makes true**
- One unit and one size for what a user can meet, in place of dozens. "The factor this node needed" is one clean number.
- Work that nobody thought to charge is counted, if it uses this arithmetic and runs inside a question. That closes most of `some-work-inside-the-searches-is-counted-by-no-cap` by construction.
- Making the kernel faster lets it answer more within the same cap.

**What it leaves possible**
- A new cache that forgets to store its cost would make a refusal near the cap depend on history. So one type should be the only way to keep a result, with a gate against others, and a nightly run should compare counts with stores full and empty. **This is the design's real price.** Eight questions of 48,136 still moved (by at most 0.09%), and nobody has traced why.
- Pure `f64` or symbolic work is under-counted. With margins, 1.3% of the time at worst is more than ten times off, by suite. For questions of 0.1 s and more, the spread from p10 to p90 is 1.5 to 2.8.
- A question that nothing can answer may take the full minute, where some are refused sooner today.
- Checks that only a test build runs must not be counted, or a test and a shipped build would refuse differently. `replay_or_prove` works held values out again in test builds, so this is a real case.

**The size.** Set it from the logs: the dearest question that answers, with room above it. The heaviest listed for `sweep` is 1.06 billion units, about 25 s, so 2.5 to 4 billion, one to one and a half minutes. PR 9813 put today's volume constant at about 80 s for a torus, so this is a familiar size. (unsure of the number, likely of the method)

**What stays outside.** A volume's first reading of each face is counted but not charged to the cap (Ev, PR 9813). The same reason covers `structural_via`: work done once over the model is not a search. A budget that a caller states for a measurement is untouched.

**Worked examples**
- *The loft (0.6 turned, 0.05 m).* Today it is refused after 1.5 s, because one wall needs more than 16,384 samples. At about 0.3 ms a sample, twice that is some 10 s, well inside a minute. The fit should pass, and the shell should build at factor 1 in about 340 s. (likely, not run)
- *A many-faced planar solid.* Today the embedding cap of 65,536 pairs stops it at roughly 700 to 1,300 faces (PR 7101's estimate), after about 3.5 s of work. A minute would reach roughly 12,000 to 23,000 faces. (arithmetic only)

**Reversible?** Yes. Sizes, weights and the set of questions are constants. Going back to steps loses nothing stored in a document.

## PR 11000's question, weighed afresh

| Reason given there | Now |
|---|---|
| Larger caps buy the same answers | Stands |
| A total says little about seconds | Falls for work that the unit sees. The volume's first reading, a third of the tour, would have to be counted too |
| The refusal can name the wrong question | Weakens: with one unit, a refusal could list where the work went |
| Caps count in unlike units | Falls |

**The reason that decides it.** How hard a question is and how large a model is are two things, and one number cannot limit both.
- Say that a plate has 600 holes, each needing 0.2 s (made-up needs). A total of one minute refuses it, although nothing in it was hard, and the refusal has no hard question to name.
- Make the total large enough for the loft's 337 s, and a hopeless question may burn all of that.
- So a total could only stand beside the cap on a question, never replace it. Its one job would be the wait.

The wait belongs to the caller. For someone watching, that is a stop inside an operation. For a script or CI, the new unit makes something useful possible: a limit that the caller states on a whole run, in work, which leaves the run unfinished and refuses nothing. It would stop at the same place on a fast machine and a slow one, given the same finished results to start from. I would not build it until someone asks, but Ev should know that it becomes available, since it is nearest to "a cap that corresponds to time".

**The precedent (PR 7101).** Ev took one amount for a body's whole embedding check. That stays: it is one question with one verdict.

## Ratified text to change

- **`[failure]`, "states one bound on its work, its cap, in its own unit".** "In its own unit" goes. It entered on 2026-12-23 (`af678fecbf9`, PR 10010) as agent text. Ev's yes there was to the class, the factor and "never which answer", and did not discuss the unit. Proposed:
  > A kernel question that refines until it resolves has one bound on its work, its **cap**. Work is counted where it is done, so that no search can leave out what it does. What a question is charged depends on the question alone: a result kept from before is charged once, as if the question had worked it out. *Today's means:* one for an interval operation, two for a margin decided, at least one for each round, and one constant for every question, times the call's factor.
- **PR 11000's paragraph.** Keep "a cap belongs to one question" and "no cap says how long an operation may take". Change "a question is one search" to "one thing that an operation asks, however many searches settle it". Add: "A search inside a question may give up sooner, by a bound in its own steps. That bound says when to try another way, and not how long to wait."
- **`[tolerance.measure]`, "What a measurement spends depends … never on how its surface is cut into faces or how finely a trim curve was fitted"** (Ev, PRs 6014 and 9813). **This is a real tension.** A count of arithmetic includes some work for each face, so it cannot be exactly free of the cut. I would keep the rule for where refinement is laid and for budgets that a caller states. For the kernel's own questions I would say that the count may differ by each face's own overhead. Put this to Ev explicitly. How large the difference is has not been measured. (unsure)
- **`[determinism]`**: unchanged. It is what forces the rule on kept results.

## The alternatives

- **B. Keep each search's own steps, resize the caps from the measured times, and charge hidden inner searches by hand. The best rival.**
  - *For it:* it cannot depend on history (3.27 million questions agree), and kept results need no rule.
  - *Why it lost:* what is charged and what is done are kept in step by hand, which is how today's gaps arose. The embedding pair still spreads 39 times from p10 to p90, and the volume's kernel-weighted unit 34 times, so Ev's order of magnitude is missed where most of the time goes.
  - *Choose it* if a rule that binds every future cache seems worse than caps that mean time only roughly.
- **C. The new unit in every search, each sized to the same time** (the plan as posted). It lost because it lets history and code speed reach construction bounds, and so shapes. It also gives patience at inner places a meaningless size.
- **D. Foretell each step's price from its input** (control points, degree). It cannot depend on history. It lost on evidence: control points and coefficients explain the time worse than interval operations do, and the volume's weights are already such a price and fail.
- **E. One amount for each operation.** Above.
- **F. No change.** Coherent, since every search does end. It lost because "ends" then covers 41 and 83 minutes, while bodies are refused after 1.5 s.

## Confidence

- Construction bounds must keep their own steps: sure.
- One unit follows time within ten times for long questions: likely. `topo`'s suite and the corpus were not counted this way.
- Charging once for each question removes both the history and the overcharge: likely by argument, unmeasured.
- No total for an operation: likely.
- One size for all questions: likely. Separate sizes in the same unit are an easy retreat.

## For the orchestrator

- **Measure before asking Ev:**
  1. charge-once in place of charge-every-hit, over the same two suites;
  2. the source of the 8 questions that still move. The symbolic layer keeps several stores by thread that the measurement did not charge, so look there first;
  3. the count at the level of a whole section, which no table has;
  4. the count for one body cut into faces two ways.
- **If this is taken:**
  - `the-kernel-question-constant-is-uncalibrated-…` becomes calibrating the one constant;
  - `some-work-inside-…` shrinks to `chart_speeds` and to work outside questions;
  - the stop inside an operation should go up from P2, as PR 11000 already says.
- **Correct on PR 11000:** the sentence that plans "one unit for every cap, each cap set to roughly the same time".
- **Assumed:** that a section can be opened as one question at its public door. I read markers and signatures for this, not every caller.
- **Not checked:** I ran nothing. Every figure is from `stepcost/` at the branch's current head, from PRs 7101 and 9813, or is arithmetic on those.
- **Off the question:** the embedding cap also refuses planar solids by face count. By PR 9813's reasoning, the first pass over near pairs of faces might not be charged either. That is a question for the EMBED program.
