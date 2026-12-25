DESIGN: what a bound on work belongs to

## Recommendation (likely)

**A cap belongs to the decision that spends it, and the caps stay unshared. The factor belongs to the call. How long a call may take as a whole belongs to neither: it is the caller's stop, which the kernel's operations do not yet hear.**

"Decision" is `[tolerance.recourse]`'s word: the one question a site asks, with one story and one recourse. This is what the code does today (`Cap` × `WorkAllowance`), so the next units hand down what unit 1 built. Three things change: one sentence of DESIGN, one claim in `work.rs`, and item 8 of the tracker row closes as "weighed, not built".

The reasons, in order of weight:

1. **A refusal is then a function of the thing it refuses.** Under a cap of its own, whether face A's fit is refused depends on face A and the factor. Under a pool it also depends on the order of asking, what a cache served, which thread filled a kept reading, and how the rest of the body is cut into faces. Ev is right that none of that can move geometry. It does move what the refusal means: it names face B and offers B's lever when A spent the work. `[tolerance.recourse]` says a refusal offers only what its decision makes true.
2. **The pool's stated advantage is not there to collect.** The tracker says "the total is what bounds the wait". The waits people have met here are operations that reached no cap:
   - the twisted loft's shell: 2 s in a fit that hits its cap, 400 s in the sections between fits;
   - `work/green/the-tilted-rods-other-spins-row-runs-past-two-hours-at-1e-12-locally.md`: 2096 s at the default ε, and it passes;
   - `work/green/main-red-the-mesh-budget-job-runs-six-hours.md`.

   A pool small enough to bound those waits would refuse rows that answer today. A pool large enough not to would protect nobody.
3. **"A hard face gets what the easy ones leave" is the same trade as raising the constants.** A pool at the same worst-case total answers more. It pays with slower refusals for hopeless questions: a fit that refuses in 2 s today would first burn every earlier face's leftover. Larger constants buy and cost the same, with no machinery.
4. **Existing sharing already follows this rule.** A measurement's faces share the caller's budget, because the predicate over the whole enclosure is one decision. `bisect::Budget` "may span several walks" of one proof. The clearance walk's `max_cell_pairs` is "whole-query". So Ev's "a shared pool is fine" is already true wherever several parts make one decision.

A deposit pool for each operation (final state B below) is coherent and defensible. I lean against it for reasons 1 and 3.

## Premise check

- **"A pool changes what is in it and no signature" is false** (sure). This is in `work.rs`, PR 10010's body and the tracker.
  - `WorkAllowance` is `Copy`, `Eq` and `Hash`, is passed by value, and is compared by `refusals_hold_at`.
  - A pool is a count that callees decrement, so it needs `&mut`, a new signature everywhere.
  - The alternative is a shared atomic inside the value. Recipe nodes run in parallel (`eval/crew.rs`), so which node drew first would be the thread schedule's choice. That breaks `[determinism]`.
  - So what units 5 and 6 thread through about 875 signatures does depend on this answer, and it wants settling first.
- **The issue is evidence of a concept that nothing represents: the wait.**
  - Caps do not bound it. An operation asks an unbounded number of questions.
  - `CancelToken`'s docs say "tokens are never threaded into kernel ops, so a node that has started finishes".
  - So nothing protects a person from a 400 s node, and a larger factor lengthens it.
- **What a cap is for** (likely).
  - A floor and a stall rule already end a refining loop, which is what units 4 to 6 established. But the work before the floor can be exponential.
  - A cap is the kernel's deterministic stand-in for patience, for a caller who is not watching: a script, CI, a test.
  - It has to be a count and not a clock, so that the same document refuses alike on every machine.
  - The factor is that caller's patience for each decision. A watching caller's patience is the stop.
- **"Unlike units" does not trouble the factor, with one exception.** The factor has no dimension. But a cap counted in halvings or depth is the logarithm of work: a factor of 2 on 12 halvings is 4096 times the work. That is filed under "Off the question" below.

## The final states

**A. One cap per decision, times the call's factor (recommended).**
- *Makes true:* a refusal and a need (`WorkNeed`) are functions of the question's input and the factor. Refusals can be kept, served and compared by factor. A parallel map hands each slot a copy. Needs join by max in any order.
- *Leaves possible:* a body with one hard face among easy ones is refused at 1 and costs a retry. The whole wait is unbounded by any cap, which the stop answers.
- *Reversible:* to a pool only by changing every signature again. That is feasibility, kept apart from the ranking.

**B. A deposit pool for each operation.** Each question adds its cap to the operation's pool as it is asked, and may draw on whatever is there.
- *Makes true:* fewer refusals at the same worst-case total. The need is still computable in one pass, as the largest prefix ratio of spent to deposited.
- *Leaves possible:*
  - a refusal moves when the faces are reordered, or when an unrelated easy spline face is added;
  - hopeless questions refuse late;
  - only cumulative counts can pool, so a sample cap on one grid or a depth still needs the factor, and the caller has two mechanisms;
  - readings kept lazily in a value that several nodes read (`finish.rs` `Replay::gate`, a `OnceLock`) are paid for by whichever node arrives first. To keep that off the schedule, a hit must charge its recorded cost, and then the pool no longer counts work done.
- *One datum:* the tracker's quick shell that needs 2 has one bowed wall and planes elsewhere. Planes ask no fit, so they deposit nothing, and the pool gives that body nothing.

**C. A stated pool, per operation or per call, in a common unit.**
- It needs exchange rates between samples, cells and rounds, and those are invented numbers.
- It needs a size that grows with the body, so it has no default. PR 10010 already said: "The caller of a Boolean has none."
- Per call, it answers by what the cache served, as item 8 says.

**D. No caps: floor, stall and stop only.**
- The stop is a clock event. Whether a document builds would then depend on the machine, so the unwatched caller loses determinism.

## Worked: a loft with two bowed walls, shelled

Wall A's fit needs 26,000 samples fitted in total and wall B's needs 50,000, against `OFFSET_FIT_WORK` = 16,384. The two totals are illustrative. A comes first in face order.

- **The caller states** nothing, or `evaluate(doc, work_factor=4)`.
- **At 1:** the shell node refuses for A. `EvaluationError.capped` is `ReachedCap(offset_fit_work, spent≈15k, allowed=16384, work_factor=1)`, and the recourse is "allow more work, with a work factor above 1". Every other node stands.
- **At 2:** A fits, with a need of 2. The refusal is now B's, with `allowed=32768`.
- **At 4:** it builds, to the same bits as it would at any factor. `needed_work_factor()` is 4, the larger of 2 and 4, for the node and for the run. The document records nothing.
- **Under B:** both walls refuse as above, since the planes deposit nothing. With three easy fitted walls ahead of A, both answer at 1. With A stored first, A refuses at 1, and it is the same solid.

A refusal says the first capped decision only. It cannot say what would be enough, because that is not knowable short of doing the work.

## What the next units hand down

```rust
// geom_core::work: Cap, Counted, WorkAllowance (Copy, by value), Allowed, Counter, RanOut, WorkNeed: as they are.

/// An answer and the least factor it would have been given at. Sugar over unit 7's hand-joined pairs.
#[must_use]
pub struct Answered<T> { pub value: T, pub need: WorkNeed }
impl<T> Answered<T> {
    pub fn free(value: T) -> Self;                      // asked nothing that a factor reaches
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Answered<U>;
    pub fn then<U, E>(self, f: impl FnOnce(T) -> Result<Answered<U>, E>) -> Result<Answered<U>, E>; // joins needs
    pub fn with<U>(self, other: Answered<U>) -> Answered<(T, U)>;
}
impl<T, C: FromIterator<T>> FromIterator<Answered<T>> for Answered<C> {} // slot order; needs by max

// A decision: takes the allowance by value, owns its counter, answers with its need.
pub fn wall_image<T: Real>(/* … */ tol: Tol, allowance: WorkAllowance) -> Result<Answered<Image<T>>, ImageRefusal>;
//   let mut work = Counter::new(allowance.of(IMAGE_ROUNDS_CAP)); …; Ok(Answered { value, need: work.need() })

// The parts of one decision borrow its counter, and are handed no allowance of their own.
fn sweep_cells(/* … */ work: &mut Counter) -> Result<Cells, RanOut>;

// The lane tables (FittedLane, NurbsLane) carry the same shape.
type ImageLane<T> = fn(&Wall<T>, Tol, WorkAllowance) -> Result<Answered<Image<T>>, ImageRefusal>;

// A reading kept inside a value says what it was made at. A kept refusal serves that allowance alone.
struct Kept<T, E> { made_at: WorkAllowance, read: Result<Answered<T>, E> }
impl WorkAllowance { pub fn holds_refusals_made_at(self, made_at: Self) -> bool; } // editor-core's refusals_hold_at, moved down
```

`Answered` is the general form of what `StagedMove`, `Shelled` and `VerbOut` each do with a `need` field. Over several hundred signatures a forgotten join under-reports the need, and nothing checks it. `Answered` is a convenience and is yours to take or leave.

## Ratified text

**`[failure]`.** The sentence "For the same reason a question may be refused for what others spent before it, so questions may draw on one shared cap." was written by the orchestrator on PR 10010 from Ev's comment. Ev's own words permit a pool ("fine and may be better") and require nothing. I would replace that sentence, and the "Today's means" after it, with:

> **A cap is spent by one decision** ([tolerance.recourse]): the one question a site asks, however many parts it reads (a measurement's faces, a proof's walks). So whether a question is refused turns on that question and on what the call allows, and on nothing else the run did: not the order of asking, a thread, what a cache served, or how the rest of the body is cut into faces. Questions could draw on one shared cap without moving any geometry; they do not, because the refusal would then name a question that was not the hard one, with a recourse that is not true of it. How long a call takes as a whole is no cap's to bound: that is the caller's stop, which decides nothing and is no refusal. Today's means: each cap is a constant of its own decision, times one work factor, which the call states and the document does not record. *Not yet:* an operation that has started does not hear the stop (row to file).

`[tolerance.measure]`, `[failure.taxonomy]` row 6 and `[determinism]` stand.

Not ratified text, to change with it:
- `work.rs`, `WorkAllowance`'s "so what the allowance holds can change without a signature moving";
- tracker item 8, and unit 7's last line ("For unit 8: …").

## What Ev decides

- **Already follows from Ev's words:** the per-question cap times a factor ("the factor makes sense"). Units 5 and 6 can thread `WorkAllowance` now.
- **One question for Ev:** "Caps stay one per decision and are not pooled, for the reasons above: yes?" It needs Ev because the DESIGN sentence binds future work, and because Ev said that a pool may be better.
- **A second design question, not ready to ask:** whether the stop reaches inside an operation, and how. It wants its own row and its own weighing.

## Off the question, for the orchestrator

- **The stop inside operations** (row to file; I filed nothing, since the brief is read-only).
  - It would travel the same signatures as the allowance, to the same loops, since every counted loop is a place to poll.
  - Unlike a pool, a stop flag is state that is only read, and everything after it fires is discarded. So it has none of the pool's determinism trouble.
  - It could ride in the opaque allowance at the price of `Copy`.
  - Decide whether it is wanted before unit 6's 750 signatures, or accept touching them twice.
- **Depth caps under a linear factor** (likely).
  - A `Cap` counted in halvings should take the factor as `+⌈log₂ f⌉`. Or the cumulative count that it implies should be the cap, as `bisect.rs` already frames it with `Budget::implied_by_depth`.
  - Otherwise `work_factor=2` means twice the work at one site and its square at another, and `WorkNeed` is quantised to match.
  - This is for the unit that first hands the factor to a depth.
- **Lazily kept refusals** (likely a defect once the factor arrives).
  - `injective.rs` `PlaneImage` says "a derivation refused is not tried again". `bound_side.rs` `ChartLever::read` and `solid_contain.rs` `SelectionInfinity` are of the same kind.
  - `SelectionInfinity` notes "The key has no tolerance, since `Tol` has one value; were there two, it would need it". An allowance has many values in one process.
  - `Kept` above is the shape that fixes it.

## Confidence and what I did not check

- Recommendation: likely.
- "No signature changes" is false: sure.
- Caps do not bound the wait that people met: sure, from the three rows cited.
- The decision criterion explains today's shared budgets: likely.
- B's schedule hazard through `Replay::gate`: likely. I read its docs and not every reader.
- Unchecked:
  - which face a shell reports first. I assumed face order and the first `Err`.
  - the worked example's sample totals;
  - `capscale/the-list.md` on the scratch branch, which I did not read.
- I ran nothing.
- **A measurement that would sharpen B's case:** over the rows that end at a cap at 1 and answer by 8, the share that the same operation's earlier unspent caps in the same unit would have covered. The recorders on `scalar/cap-switch-scratch` could give it.
