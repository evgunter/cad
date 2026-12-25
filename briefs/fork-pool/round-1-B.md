DESIGN: what a bound on work belongs to

## Recommendation

**A bound on work belongs to the question that spends it. How long to wait belongs to the call, and is said by stopping the run, never by a refusal.** (`likely` overall; no shared pool: `sure` on the argument below)

- Keep what is built: each cap is a constant of its question, times one factor that the call states. Hand no pool down.
- Replace the permission "questions may draw on one shared cap" with the principle (words below).
- Unit 6 can go on now. **The signatures are the same under every answer here, a pool included**: `allowance: WorkAllowance` by value, `WorkNeed` back.
- One addition, separable: let the same value also carry the caller's stop, so that a run can be stopped inside a long operation (`likely` as design, `unsure` that unit 6 is the time).

**Terms.** *Question*: one search that refines until one thing settles, and is answered or refused as a whole (one wall's fit, one volume's sign, one body's embedding). *Operation*: a shell or a boolean; it asks many questions. *Cap*: a question's bound on its own work. *Factor*: the whole number, at least 1, that multiplies the caps. *Pool*: one amount that several questions spend in turn. *Need*: the least factor at which an answer comes (`WorkNeed`). *Stop*: the caller's `CancelToken`.

**The reason, in one step.** Whatever a pool of size P answers, a cap of P on each question also answers, for the same work, since each spends no more than their sum (`sure`; it is arithmetic, for questions that count one unit). So the only thing that a pool does and caps cannot is **refuse a body for its total, when every question on it was within reach**. That is worth having only if the total is what must be bounded. It is not:

- **Ev has said twice what the bound is for.** PR 8918: "is this a 'prevent running forever' kind of cap", answered yes. PR 7101, on the embedding check's budget: "a 'don't make the program hang forever' backstop rather than a sharp bound". One cap per question gives that: the total is linear in the questions asked. A pool only sharpens the total.
- **The total does not bound the wait.** The twisted loft (turned 0.6, shelled 0.05 m, ε 1e-9) is refused at a cap after 2 s at factor 1, and builds at 2 in 400 s with nothing refused. The tracker's timings of such shells put the time in the sections between the fits, not in the fits. A pair, a cell and a sample also differ in price by an order of magnitude or more.

If hard faces are refused too often, the remedy is a larger constant or factor. A question that stays under its cap costs nothing more for it.

## Whom it protects, and from what

| Bound | Belongs to | Protects | When spent |
|---|---|---|---|
| Cap × factor | the question | whoever cannot stop the run (a script, CI, a replay on load) from a question that would never end | a refusal: it says something about that wall |
| Member budget (built) | the run | the same person, from a family too large to hold | an unfinished run, `Underway` |
| Stop (built between nodes; not inside one) | the call | the person waiting | an unfinished run: it says nothing about any wall |

A pool is a limit of the third kind that reports itself as the first.

## Premise check

- **Ev's point stands, and I do not use the reason that Ev rejected.** A refusal that depends on what was spent before is legitimate. Nothing below rests on it being wrong.
- **PR 7101 (2026-11-18) is the nearest precedent, and neither the brief nor the tracker row cites it.** Two designers split over a budget per face pair or per body. Ev chose per body, charged only for what that ask spends ("not stored"), and accepted that the refusal then follows the route. So a cap may span faces that do nothing for each other. My rule keeps that: embedding is one question with one verdict. It does cost me one argument: I cannot say that independent faces must never share.
- **Item 8, "the total is what bounds the wait"**: false as measured, above.
- **Item 8, "one operation is the widest it can span"**: not forced. PR 7101 already lets a reused answer cost nothing.
- **The brief, "what is handed down is what this question decides"**: true of what the value holds, not of the signatures. I compiled a small model with the 1.97 toolchain, warnings denied: `WorkAllowance` gains a lifetime and a borrowed stop, and functions and function-pointer types that say plain `WorkAllowance` are unchanged. Only structs that hold one would write the lifetime. A pool could be borrowed the same way (`likely`; not compiled).
- **"82 of 118 caps were reached"** includes tests that hand a loop a tiny budget, and there are no totals per operation. It is no evidence for a pool or against one.

## One body with two hard faces

A block with four fitted walls, shelled. In samples: A needs 4,000, B needs 6,000, two easy walls need 100 each. The cap is 2,304. The needs are illustrative, the cap is real, and walls are asked in the order easy, A, easy, B. Real refusals fall a little under the limit, since no round starts that would pass it.

**What the caller states:** `evaluate(doc, work_factor=1)`, and a `cancel` token if it may lose patience. Nothing about the body.

| Factor | Result |
|---|---|
| 1 | Refused at A. The refusal names the face, `offset_fit_sample_cap`, the samples spent of 2,304, and the factor in force. Recourse: "allow more work, with a work factor above 1", beside the fit's own |
| 2 | A fits. Refused at B: "above 2" |
| 3 | Built. A caller who doubles gets here at 4, with the same body |

**What the evaluation reports:** `needed_work_factor()` is 3, the larger of A's 2 and B's 3. It is 3 whatever the walls' order, the factor in force, or what came from the cache. So it is the factor at which the document opens from nothing.

**If the caller stops while B is fitting:** the run returns `Underway`, the shell is owed, and there is no refusal. B is not called hard, because nobody found that out. (Today the shell finishes first.)

**The same body with a pool of 4 × 2,304 = 9,216:**
- At factor 1 it is refused at B with 5,016 left. The body needs 10,200, so it is refused for 11% in total, though each wall is within 9,216. A cap of 9,216 on each wall builds it at factor 1.
- In the reverse order the refusal names A, the easier of the two.
- If B could never be fitted, B burns all that the others left before refusing, and does so again at each edit that asks again, since a prior serves no refusals.

## Every coherent answer, as a final state

1. **Per question, plus the caller's stop (recommended).**
   - *True:* a refusal is about the wall it names; its recourse works on that wall; the need is one number that no order, schedule or cache moves; a wait ends when the caller says so.
   - *Leaves possible:* a run with many hard walls is long if nobody stops it. A caller meets one refused wall at a time.
   - *Reversible:* yes, by changing what the value holds.
2. **Per question, no stop inside an operation (today).** Coherent and sound. It loses only because nothing ends a 400 s shell once it starts. If the stop is not wanted now, choose this, and unit 6 is unchanged.
3. **A pool per operation.** Coherent, and legitimate by Ev's words. It loses on these:
   - *It adds only refusals* (the step above).
   - *Its size has no good home.* A constant refuses a large body of easy walls, and one union of many is refused where a chain of two-body unions passes. A size that grows with the number of questions is today's caps again, plus dependence on order.
   - *The refusal points where the pool ran out, not at what spent it*, so "split this face" may be no recourse (`[tolerance.recourse]`). The clearance walk has this defect already: `work/embedgate/a-budget-spent-before-the-walk-names-the-first-pair-not-the-one-that-spent-it.md`.
   - *A hopeless question takes everything.* In the embedding check's shared budget, two pairs of one ball's bands took 91,850 of 92,093 splits. Asks that ended on that budget cost 5,095 s of one census, each running to the end. The snowman's cause was a defect in a reading, not too small a budget.
   - *The need becomes a sum.* Under "a reused answer costs nothing" it reports what this run spent, not what opens the document.
   - *It must pick shares or an order for parallel faces, and a common unit* for samples, cells and rounds.
4. **A pool per call or evaluation.** All of 3, and it must grow with the document. Edits that each fit add up to a document that is refused when reopened. This is the worst fit to "an edit costs what it changes".
5. **A counted budget per run that stops the run.** Coherent, since it ends in `Underway`. It would serve a caller who can neither cancel nor wait. Nobody has asked for it, and its count is not time. It can be added beside 1 later.
6. **No caps, only stops and floors.** A script or CI has nobody to stop it, and some floors are about 2⁵⁰ pieces away.
7. **A time limit.** As a refusal it breaks `[determinism]`. As a timer that raises the stop it is fine, and the caller can write it with 1.

## What the next units hand down

Needed by unit 6, and unchanged from today:

```rust
pub fn shell<F: FinishedBody>(body: &F, thickness: F::Scalar, tol: Tol, allowance: WorkAllowance)
    -> Result<Shelled<F::Scalar>, ShellError<F::Scalar>>;
// Each step on the way down takes it by value, and answers with its need:
fn ruling_sweep(/* … */ allowance: WorkAllowance) -> Result<(Swept, WorkNeed), SweepRefusal>; // illustrative
let mut work = Counter::new(allowance.of(SWEEP_WORK)); // a cap: the factor scales it
```

With the stop, in `geom_core::work`:

```rust
#[derive(Clone, Copy, Debug)]            // no Eq: two calls compare their factors
pub struct WorkAllowance<'a> {
    factor: NonZeroU32,
    stop: Option<&'a AtomicBool>,        // lent by the run's CancelToken
}
impl<'a> WorkAllowance<'a> {
    pub const ONE: WorkAllowance<'static>;
    pub const fn times(factor: NonZeroU32) -> Self;
    pub const fn until(self, stop: &'a AtomicBool) -> Self;
    pub const fn factor(self) -> NonZeroU32;
    pub const fn of(self, cap: Cap) -> Allowed<'a>;    // cap × factor, and the stop
    pub const fn fixed(self, cap: Cap) -> Allowed<'a>; // construction: no factor, but the stop
}
// Counter::admits is false once the stop is raised, so every capped loop leaves by the exit it has.
```

- `EvalOptions` keeps the factor, and the run adds its token when it calls an operation. `refusals_hold_at` and `PriorSeat` compare the factor.
- **Why one value:** both are what the call says about work, both go to the same loops, and unit 6 walks that path once. An ambient flag would also work, since a stopped result is discarded, but then no signature says that the function can end early.

Conditions, if the stop is built:
- **Whatever an operation returns after a stop is discarded, answers as well as refusals.** 84 bounds return what they had reached, and check 4 passes an edge undecided. The run looks at the token after each operation and returns `Underway`. A direct Rust caller holds the token and does the same.
- **No memo keeps a value computed under a raised stop.** `geom_brep::memo::read` keeps whatever its closure returns, for the life of the thread.
- `RanOut` says that it was stopped, so that a direct caller is not told to raise the factor.

**One condition holds with no stop at all:** those memos are keyed on a function's whole input. If unit 6 takes the factor into a memoized function, the factor must enter the key, or only answers may be kept. The tracker row does not mention this (`likely`; I read the memo's contract, not each call site).

## Ratified text

**`[failure]`.** Take out "For the same reason a question may be refused for what others spent before it, so questions may draw on one shared cap." Put in its place, keeping the "Today's means" sentence after it:

> **A cap belongs to one question, and is there so that no question runs forever.** It is a backstop, and bounds neither the wait nor the body: an operation asks many questions, each under its own cap. One cap spans all that its question reads, so a face may be left undecided for what others spent before it, which changes no geometry. **How long to wait is the caller's to say, by stopping the run**, and a run that was stopped is unfinished and refuses nothing (Cancelation).

- *Provenance:* the sentence taken out is the orchestrator's wording of Ev's third answer on PR 10010 (that PR's last commit, and fork-log row 10010). Ev gave a permission and "may be better", not a decision that caps be shared.
- *It follows from* `[failure]`'s "never a hang", `[tolerance.recourse]` (a recourse is a change that would answer the refusal), and Cancelation's "one that stopped is never taken for an evaluation".

**Cancelation (Band 1)**, only if the stop is accepted. Its *Not yet* becomes:

> *Not yet:* progress reporting, and reading the token inside one long operation, where each capped loop is to read it through the work allowance that it is handed

`[tolerance.measure]`, `[determinism]` and `[failure.taxonomy]` row 6 stand as they are. A budget that a caller states for a measurement stays its own.

## What is left for Ev

- **Already follows from Ev's words:** caps exist and are typed (PR 8918); they are a backstop and not a sharp bound (PR 7101); a constant per question for the kernel's own questions (PR 6102); one factor, unrecorded, that never picks an answer (PR 10010).
- **For Ev, one question:** may the permission to share a cap give way to "a cap belongs to one question, and the wait is ended by stopping the run"? It changes a ratified sentence that Ev prompted, and Ev said that a pool "may be better", so Ev should see the step that a pool adds only refusals. Unit 6 need not wait for it.
- **Not Ev's:** carrying the stop in the allowance. It is a means to what Cancelation already lists as *Not yet*. When to build it is the orchestrator's call.

## For the orchestrator

- **On timing the stop.** For: Ev met an expensive boolean holding up unrelated work (`work/ux/an-expensive-operation-makes-unrelated-actions-slow.md`). Against: the row for it is P2 and says that nobody is known to need more yet. At least leave room: pass the allowance by value, and compare factors rather than allowances.
- **What would decide the stop's worth:** the longest time between two `Counter` reads on one thread in the 400 s shell. If it is seconds, the stop works as drawn. If minutes, the uncounted passes need reads too. Not run, since it needs a build.
- **What would overturn the case against a pool:** a caller who needs a sure limit on total counted work and cannot stop a run. That argues for answer 5, not 3.
- **The factor multiplies counts, not depths.** Doubling a halving depth squares the pieces or does nothing. When a `cap` in the list is a depth, it should stand beside the cap as a bound on fineness, as `[failure]` allows.
- **Off the question, not filed:**
  - The row `a-long-operation-reports-no-progress-and-cannot-be-cancelled` refers to `a-clearance-sweep-is-not-cancellable-inside-its-node`, which I did not find in `work/doctail`.
  - The embedding question has 65,536 pairs per solid in `topo/src/shell.rs` and per pair of faces in `topo/src/draft.rs`. This may be intended; it belongs with CLEAR or EMBEDGATE.
  - In Python, Ctrl-C probably does nothing until `evaluate` returns, since it runs with the GIL released and I saw no signal check (`likely`, not tried).
- **Checks:** reading of the tree at `880b51a8a4`, of PRs 6102, 6287, 7101, 8918 and 10010, and two small models in the scratch folder (the worked example's numbers, and the type above). No workspace build and no test was run, and nothing in the tree changed. The timings are the tracker's, not mine. The clone is shallow, so provenance comes from the PRs and the fork log.
