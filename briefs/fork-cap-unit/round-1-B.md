# What a limit on work counts — designer B

## Recommendation

**Count work once, kernel-wide, where the arithmetic happens; let any scope state an allowance of it; and have the operation state one, shared by its questions.** PR 11000's question 1 is then answered *no*: the sentence "two questions never share one" should not land. Confidence: `likely` on the unit and the nesting, `unsure` on how many questions should keep an allowance of their own.

The reason in one paragraph: a cap today counts turns of its own loop, which measures the loop and not the work. That is why steps do not track time, why inner work goes uncounted, and why the caps are in unlike units. With one meter, a question's spend is simply the meter's change while it was open, so scopes nest for free, and "own cap or shared pool" stops being a fork: a pool is a cap on an enclosing scope.

## Terms

- **Question**: one search that refines until a value or verdict settles. **Operation**: one kernel call (a Boolean, a shell) that asks many.
- **Step**: what a cap counts today, one turn of that search's loop (a sample, a pair of cells, a round).
- **Meter**: a running count of basic arithmetic, kept beside the arithmetic. **Unit**: one interval operation (about 24 ns measured).
- **Margin**: one test of a number against the tolerance (`k_stats` sees every one).
- **Allowance**: an amount of units a scope may spend, times the call's work factor.
- **Kept result**: a value the kernel computed and holds for reuse, per thread (`geom_brep::memo::Memo`) or on a curve or surface (`geom::memo::session_memo`).
- **Hit / miss**: finding a kept result, or having to compute it.
- **Cold**: with nothing kept from before.

## Premise check

1. **The statement is right that today's steps cannot be made to track time** (`sure`). Interval operations per step explain 96 to 97% of the variance; static sizes such as control points explain less. So re-sizing the constants, or pricing a step by the size of its surface, does not get there.
2. **Re-counting alone does not give Ev what the question asks for** (`likely`). The twisted loft is refused in 1.5 s at factor 1 and builds in 337 s at factor 2. That gap is not a counting error: the first hard question refused early and hid everything after it. Under per-question caps in any unit, a factor says how long *one question* may run, and an operation's wait is the sum over an unbounded number of them. Only an allowance on the thing the caller waits for makes the factor mean "about this many times as long".
3. **The fork as posed is a symptom.** PR 11000's body already has the parts of one question share a cap (PR 6102, PR 7101), and has an inner search's work count against the outer cap. Both are sharing. Forbidding it one level up needs a distinction ("one search, one unit") that disappears when the unit is common.
4. **On PR 11000, only three comments are Ev's own words** (25 Dec 11:40, 26 Dec 05:56, and the quoted PR 10010 answer). The long ones are the orchestrator's under the same account; I weighed them as agent text.

## The design, as a final state

**1. One meter.** The interval backend counts each operation, the decision funnel each margin, the symbolic node constructor each node, each at a fixed whole weight. Plain `f64` arithmetic cannot be counted in place, so named primitives that do known work (a spline evaluated, a curve read) charge a stated amount. Allocations are not counted: they are an accident of the implementation.
- Measured: time per unit stays within 2.2 to 4.9 times (p10 to p90) for questions of 1 ms and more, 1.5 to 2.8 for 0.1 s and more, 4.8 on the demo tour with weights that never saw it.
- It rides across `par_map` the way a job's role already does (`k_stats::Spawner`): set aside per job, the job's total handed back, summed in slot order. Integer sums do not depend on the schedule.

**2. A count is a function of the scope's input alone.** This is what `[determinism]` and `WorkNeed`'s contract ("a function of the question's input") need, and what an arithmetic count breaks unless kept results are handled: 0 units warm against 14 million cold at the extreme.
- Principle: a scope is charged what it would spend cold.
- Current means, two candidates. *Charge every hit what its miss cost* is measured: the same warm and cold in all but 8 of 48,136 questions, at 8 bytes an entry, but it over-counts repeated reads (2.2 times over one suite, 28 times in the heaviest body). *Charge a kept result once per scope* removes the over-count and was not measured. I lean to the second (`unsure`); either is pure.
- Every kept result must go through one of two doors that do the charging (`Memo`, and a cost-carrying cell in place of a bare `OnceLock` for readings held on geometry), with a gate, as rayon maps have one. Otherwise an uncharged cache silently makes a refusal depend on history.

**3. Allowances nest.** A scope that states an allowance is refused when the meter passes it; work counts against every open scope. `Cap` keeps its name and loses its unit; `Counted::unit` goes.

**4. The operation states one**, a single constant times the factor. A question draws on it. A question states a smaller one of its own only where that earns its place: a loop with no floor and no stall rule, where a small allowance is the only thing that ends a hopeless search early. As such loops gain a stall rule, their own allowances go.

**5. A refusal names the scope that ran dry and who spent it.** The meter gives each named question's spend, so an operation's refusal carries the open question and the dearest ones. Advice such as "split this face" attaches to the dearest, not the last.

**6. Parallel questions settle in slot order.** Job *i* is refused when the finished spends of lower slots plus its own pass what was left at the fork. That reads only lower slots, so no schedule reaches it. Jobs past the first refused slot are moot and may be cancelled. Overrun in CPU work is bounded by the thread count.

**7. Work whose amount is fixed by the input's size is metered and never refused.** This keeps Ev's PR 9813 ruling on the volume's first reading and states its principle: an allowance is for search, whose cost cannot be told beforehand. The closed-form structural checks and a found curve's first hull are the same kind. So the promise is "wait about factor times the allowance, plus one reading", and each such piece says on its page that it is of this kind.

## Worked example: the twisted loft, shelled

Take an operation allowance of 2^34 units, about 7 minutes at 24 ns (the size is made up; the build needs about 1.4e10).

| | today | per-question caps, common unit | operation allowance only |
|---|---|---|---|
| factor 1 | refused at 1.5 s, names a wall's fit | refused or built by whether each question fits its own size | builds, 337 s |
| factor 2 | builds, 337 s | builds, up to (questions × size) | builds |
| a body twice as hard | unknown | may run for hours with every question in reach | refused at about 7 min, names the dearest questions; factor 2 builds |

## What it makes true, and what it leaves

- A factor of 2 means about twice the wait on that operation, to within the measured spread. A script gets a bound that does not depend on the machine.
- Work inside a search is counted without anyone charging it: most of `work/scalar/some-work-inside-the-searches-is-counted-by-no-cap.md` closes by construction, and the class cannot recur for interval work.
- A hard face gets what the easy ones leave. The 106 `cap` constants in unlike units become one size and a few exceptions.
- *Left possible:* a body is refused for its total though each question was in reach. That is the limit doing its job, and "allow more work" is true advice.
- *Left possible:* a hopeless question with no own allowance spends the whole operation's before refusing. This is why point 4 keeps some.
- *Left possible:* `f64`-only paths are charged by hand, so a missed charge under-counts there. That harms the time estimate and not determinism.
- *New hazard:* a kept result outside the two doors. Today's step counts cannot have it (steps and endings agreed in 3.27 million questions).
- Counting cost 0.6 to 8.3% of time on four tests.
- Reversible: sizes are constants; dropping or adding a question's own allowance changes no signature. The meter itself is the hard part to take out.

## The four reasons on PR 11000, weighed afresh

- *Larger caps buy the same answers; a pool only limits the total.* True, and with a unit that tracks time the limit on the total is the limit on the wait, which is the thing wanted. Ev chose the same on PR 7101 ("a 'don't make the program hang forever' backstop").
- *A limit on the total is not a limit on the wait.* Falls with the unit.
- *A pool's refusal points at the wrong thing.* Answered by point 5.
- *Unlike units.* Falls with the unit.
- Still standing against a wider pool: it cannot span more than one operation, since an evaluation serves finished operations from its cache and a wider pool would answer by what was cached. PR 7101's rule (a reused answer costs the finish nothing) is that same boundary and stays.

## Alternatives, and why each lost

- **A. Keep steps, re-size the constants to equal time at the median.** No new mechanism. 33 of 78 searches still vary more than tenfold; one (`REGULARITY_CELLS`) by 8,800 times.
- **B. Keep steps as the deciding caps; add the meter for reporting only** (progress, the factor an answer needed, calibration). The runner-up. No determinism hazard, since the meter decides nothing. But the factor keeps meaning nothing in time, uncounted inner work stays a hand-kept list, and the fork on PR 11000 stays as it was. Choose this if the hazard in "New hazard" weighs more to Ev than a meaningful factor.
- **C. The meter, per-question caps only, no operation allowance** (PR 11000 as written, new unit). Coherent. It loses on premise 2: the wait is still unbounded in the number of questions, and the stop inside an operation still has to carry it.
- **D. The meter, operation allowance and a cap on every question.** The same mechanism as the recommendation with more constants. It is where the build would start, and I would not ratify it as the end state: each own cap must say what breaks without it.
- **E. Wall-clock limits.** A document would build on a fast machine and refuse on a slow one, against `[determinism]`.

## Ratified text I would change

- `[failure]`: "states one bound on its work, its **cap**, in its own unit". Agent text from PR 10010's commit (`af678fecbf9`); the unit was not among the four decisions Ev answered. Replace with: work is counted in one unit; a scope may state an allowance; work counts against every enclosing one.
- `[failure]`: "questions may draw on one shared cap" stays in substance. It follows Ev's own words on PR 10010. "Today's means" becomes the operation's constant times the factor.
- `[tolerance.measure]`: "The kernel's own questions each state a constant" becomes a draw on the operation's allowance. The caller-stated budget and the unrefused reading are untouched.
- `geom_core::work` docs: `WorkNeed::and` takes the largest need, which presumes independent caps. Within one operation needs add; across operations the largest still holds.
- One clarification to ask for explicitly: `[failure]` should say that a count is a function of the input alone. Today that holds by accident of what steps are, and nothing states it.

## What the orchestrator needs to act

- **Not checked:** whether the count is the same in a debug and a release build (a `debug_assert!` that does interval arithmetic would count). `[determinism]` promises "same build" only, but tests that pin a refusal would differ by profile.
- **Not checked:** the 8 questions that still move when hits are charged (untraced in the report); the symbolic tier's per-thread gcd memo, which was not charged; `topo`'s `tests/all`, the corpus and `topo` under the new unit, which were not counted.
- **Not measured:** charging a kept result once per scope; how many loops lack a floor or stall rule and so need an allowance of their own (the census in the cap row's unit 5 is the source); the size of the operation's allowance.
- **Assumed:** that the roughly 200 once-cells in the five covered crates are mostly local to one question's own structures, since the measurement's patch reached purity by touching seven files. I did not read them all.
- **Feasibility, apart from the ranking:** the meter is a few sites; moving 106 caps onto it and deleting their counters is large, and the two charging doors need their gate before any cap reads the meter.
- **Off the question:** the 136 `construction` bounds keep their own step counts and no factor, rightly; nothing here touches them. I found no new defect to file.
- I started no build, posted nothing and changed nothing. Measurement read at `89563db7973` on `scalar/what-a-step-costs`; scratch is `/tmp/claude-0/s/551353164796/scratchpad/fork-cap-B`.
