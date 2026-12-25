DESIGN: what a bound on work belongs to

## Recommendation (likely)

**A cap belongs to one question. The parts of one question share it, and two questions share none. A limit on how long someone waits belongs to the call, and it is a stop, not a cap.** So there is no pool per operation or per call. Hand down one small opaque value that carries the call's work factor and has room for the caller's stop.

The reason is that one bound is being asked to do two jobs.

1. **Giving up on one question.** A search that cannot tell it is hopeless must still end soon, and say which question it was. This protects the caller from one bad question, and it is where the kernel asks leave to spend more. Only the question knows its unit and how much is unusual for it.
2. **Bounding the wait.** This protects whoever is waiting, and it is in seconds. Only they know how long is too long. Caps do not do this today: a twisted loft's shell *builds* in 400 s of a release build with every cap in force. One step of the embedding walk took about 1 ms on some bodies and about 0.3 s on others (different harnesses).

A pool compromises between the two. If it is large enough for the dearest operation that builds, every hopeless question costs minutes. If it is smaller, it refuses bodies that build today.

Terms:
- *Question*: what one reading answers, by one value or one verdict, however many faces it reads (a body's volume; whether a body is embedded; one wall's fitted offset surface).
- *Cap*: a bound whose spending refuses. *Construction bound*: one whose spending picks a value or a route, and which is never scaled.
- *Factor*: the whole number a call states, which multiplies the caps.
- *Pool*: one amount that several questions draw on. *Stop*: the caller ending the call.

## Premise check

- **The brief omits two rulings that bear on this.** Both pool over the parts of one question.
  - PR 6102 (2026-10-31): a measurement has one budget per question over all its faces. Ev: "if it has a budget that it runs out of, it should refuse", and for the kernel's own questions "fixed constant for now because it's easy and we can change it later".
  - PR 7101 (2026-11-18): offered N per pair of faces or N per body for the embedding check, Ev took per body, with nothing stored for reused answers, "since this is, like, a 'don't make the program hang forever' backstop rather than a sharp bound". That accepts that a refusal follows the route by which a body was built.
- **So shared caps exist already**: `KERNEL_QUESTION_WORK` over a body's faces, `Budgets::max_cell_pairs` over its face pairs, `bisect::Budget` over several walks. Only sharing *between* questions is open.
- **I use no argument Ev has answered.** That a refusal depends on what was spent before it is no objection here.
- **`[failure]` is in two minds.** It says a question "states one bound on its work, its cap", and later that questions "may draw on one shared cap".
- **The factor alone does not earn several hundred signatures.** Doubling every cap gained 15 answers among about 581,300 (the row's table). The suites are biased, since rows are written to pass at today's caps. The stop is the better reason for the plumbing: the loops that would read the factor are the ones that must read a stop.
- **What is handed down does not turn on pool or no pool.** Either fits behind the same opaque value. `WorkAllowance` cannot hold a stop, because evaluations store it and compare it by equality.

## The final state, on one body

A block with two bowed spline walls, left and right, is shelled. Each wall's offset must be fitted, and each fit is one question. Say the left needs 3 times its cap and the right 5. Those needs are invented; the caps are real (`offset_fit_sample_cap`, 2304 samples; `offset_fit_work`, 16,384 samples in total).

| | Cap per question (recommended) | One pool per operation |
|---|---|---|
| Caller states | `work_factor` (1 if silent), and may hold a stop | the same |
| At 1 | refused at the left wall, in about 2 s | refused when the pool is dry, at whichever wall is then asking |
| Refusal says | the left wall's fit reached 2304 samples, its best error against the tolerance, "allow more work, with a work factor above 1, or split the face" | the shell ran out during the right wall's fit; splitting that wall may be the wrong advice |
| At 4 | left fits; refused at the right wall, by name | depends on the sum |
| At 5 and up | builds | builds if the sum fits |
| Evaluation reports | `needed_work_factor()` = 5, the larger need | the sum over the pool; ten easy walls added elsewhere raise it |

- `EvaluationError.capped` is unchanged: a `ReachedCap` with the cap's name, unit, amount allowed, amount spent and factor.
- Easy faces cost the same at any factor. A script can double until it builds (8 here), read the need, and state 5 from then on.
- A caller who will not wait sets the stop, by a button or a timer. The shell ends at its next unit of work. That node has no result and none of its refusals is told; settled nodes keep theirs.

**Makes true:** a refusal is about the thing it names. A hopeless question costs its own share. An edit to one wall never makes another run out. Questions can run in parallel with nothing to settle between them. The need is a maximum.
**Leaves possible:**
- An operation of many questions can run long, within the sum of their caps, until it is stopped.
- A caller sees one refusal per try, so two hard walls take two retries.
- A question over many parts can still refuse for having many (PR 7101's thread extrapolates 700 to 1,300 planar faces for the embedding check). The factor is the way out once it reaches there.

**Reversible:** both ways, behind the opaque value.

## What the next units hand down

```rust
// geom_core::work. `WorkAllowance` stays: the comparable value that options and evaluations store.

/// What a call lets the kernel spend on it, from the public door to each question.
/// Not `Eq` and never stored: it borrows the caller's stop.
#[derive(Clone, Copy, Debug)]
pub struct Work<'a> { allowance: WorkAllowance, stop: Option<&'a AtomicBool> }

impl<'a> Work<'a> {
    pub const fn new(allowance: WorkAllowance, stop: Option<&'a AtomicBool>) -> Self;
    /// The cap times the factor, for a bound on one object's size.
    pub const fn of(self, cap: Cap) -> Allowed;
    /// A fresh count for ONE question. Its parts borrow it (`&mut Counter`) and never open their own.
    pub const fn count(self, cap: Cap) -> Counter<'a>;
    pub fn stopped(self) -> bool;
}
// Counter::admits is false once stopped. RanOut then says "stopped", and offers no factor.

// Seams that change type. What comes back is as today: `WorkNeed` beside the answer, joined by max.
fn run_shell(&self, operand: &T::Finished, tol: Tol, work: Work<'_>, door: T::ShellDoor)
    -> Result<VerbOut<T, ShellNaming>, VerbError<T>>;
fitting: fn(Arc<NurbsSurface<T>>, T, Tol, Work<'_>) -> Result<(SurfaceSpec<T>, WorkNeed), OffsetFitError>;
// The same parameter crosses `FittedLane`, `NurbsLane` and `ShellDoor`. In editor-core, the existing
// `Stop` (token, member budget, allowance) gains `fn work(&self) -> Work<'_>`.
```

Rules for those units:
1. Hand down `Work`, never a `Cap` or a number, until a question begins. The question's reading opens the one `Counter`.
2. A part that opens its own count multiplies the cap by the number of parts. Look for that at each listed cap.
3. A refusal over many parts names the part that spent the most, not the one it stopped on.
4. **A cap counts work that adds up, never a depth of halving.** Doubling a depth can square the work. `PAIR_BOUNDARY_DEPTH` and `patch_halvings` are typed `Cap` in halvings, and `ROW_DEPTH` is a bare depth. Each is either a floor (nothing finer is read, so more work is no recourse) or becomes a count of pieces (`Budget::implied_by_depth`).
5. A bound whose spending goes on to another route is construction, and is handed no `Work`.
6. **Order the units by where time goes, not by where caps are.** Do the ruling sweep (about 125 signatures) first. Do the wall image (about 750) only once measurement 1 or 4 below shows that a caller would meet its caps or wait in its loops.

The `Work` type is likely. That a stop should act through `Counter::admits` is unsure. It is sound because a cap never picks an answer and the evaluator drops a stopped node's result. Three things need care, in the stop's own unit: loops with no counter would not see it; a store that outlives the operation must not keep what was refused under it; and the fit has an `unreachable!` that assumes a cap with nothing spent admits its first grid.

## Alternatives, and why each lost

- **A pool per operation, in place of the caps.** This is the best rival. It is one number where there are dozens, it is close to Ev's "don't hang" purpose, and a hard wall gets what easy ones leave. It could build at factor 1 a real case refused today (a loft twisted by 0.6: refused after 2 s, built at factor 2 in 400 s). It lost for four reasons:
  - (a) A hopeless question drains the pool before it refuses. In one census of the embedding check, refusals took 61% of the seconds.
  - (b) Every loop needs a price in a common unit, so the constants stay, and the true price seems to vary by hundreds of times between bodies.
  - (c) It needs a term for size, or large bodies refuse for being large.
  - (d) It names whoever asked last, as one pooled question already does (`work/embedgate/a-budget-spent-before-the-walk-names-…`).

  Sizing the fit's caps larger gets most of its gain, and can change no answer.
- **A pool on top of the caps.** It answers nothing new and only adds refusals. It bounds the wait alone, which a stop does in the caller's own unit.
- **A pool per kind of question in one operation** (all fits of a shell). It needs no common unit, but (a), (c) and (d) stand.
- **A cap per question, plus what its siblings left over.** It gains the twisted loft, and lets every hopeless question drain the leftovers.
- **A pool per call.** As per operation, and refusals would also turn on unrelated nodes and on which results were reused from the last evaluation. DESIGN says no result or refusal "depends on what finished first", so results would have to wait for earlier nodes.
- **Leave everything.** Coherent, but the text permits what nobody should build, and the plumbing goes in with no place for the stop.

## Ratified text

`[failure]`, replacing from "For the same reason a question may be refused…" to "…the document does not record.":

> **A cap belongs to one question**, which is what is asked once and answered by one value or one verdict, however many faces it reads. The parts of a question share its cap, so a hard part gets what the easy ones leave, and whether one is refused may depend on what the others spent, since no answer does. Two questions share none, so a refusal is about what it names, and a question that cannot be answered gives up after its own share. **A cap bounds no wait**: how long is too long is for whoever waits to say, by stopping the call. Today's means: each cap is a constant of its own question, well past what the questions that answer were seen to need, counted in work that adds up and never in a depth of halving, times one work factor, which the call states and the document does not record.

Provenance: the permission it drops is Ev's (PR 10010, answer 3); the orchestrator wrote the sentence in that PR. `[failure.taxonomy]` row 6, `[tolerance.recourse]`, `[tolerance.measure]` and `[determinism]` stand unchanged. Not ratified, to follow: `work.rs`'s docs, `CancelToken`'s doc ("never threaded into kernel ops"), the tracker row's item 8 and its "For unit 8".

## What Ev has to decide

**One thing:** may `[failure]` say that two questions share no cap, dropping the permission that Ev gave and said "may be better"? If no, the pool goes behind `Work` and no signature should change again, so the units need not wait for the answer.

- Already settled by Ev: the parts of a question share its cap (6102, 7101); running out refuses (6102); one factor, not recorded (10010).
- Already in DESIGN as *Not yet*: a stop inside one long operation.
- Ours: the type, the sizes, the order.

## Confidence, measurements, limits

- Sure: caps do not bound waits today; parts already share caps; a pool per call is wrong. Likely: no pool per operation; the handle. Unsure: that most questions reaching a cap are hopeless, which carries point (a). The doubling run suggests it and does not show it.
- **Measurement 1 could change my mind:** for each question that spends a cap at factor 1 (suites and demos), whether it answers at 8, and the seconds to its refusal. The switch is on `scalar/cap-switch-scratch`. If most answer by 8 and their siblings are easy, larger caps or a pool win.
- Measurement 2: seconds per unit, for each cap. 3: seconds for a hopeless wall to refuse with the fit's caps at 8 times. 4: where the 400 s of the twisted loft's shell go.
- I ran no build or measurement. All timings are the tracker's, from different commits and loaded machines. The 581,300 calls leave out 164 slow rows that timed out.
- A wait that a person met: Ev's report that an expensive boolean slowed unrelated actions (`work/ux/an-expensive-operation-makes-unrelated-actions-slow.md`, closed). I found no refusal at a cap that a person met, only one from a scripted drive of the viewer, since fixed (`work/clear/a-wall-exactly-at-its-required-clearance-refuses-by-budget.md`). I searched by words, not row by row.
- In the brief: "what is handed down is what this question decides" holds for a stop, not for a pool.

## Off the question

- The viewer cannot state a factor, so its "allow more work" cannot be followed (filed: `work/vseam/the-viewer-cannot-allow-more-work.md`; Python's other doors: `work/pydoor/most-python-doors-run-at-a-work-factor-of-one.md`).
- I filed nothing. For SCALAR: the fit's caps stop, after 2 s, an operation that takes 400 s and needs only twice as much (sizing), and rule 4's depths typed as `Cap`. For SHELL: one refusal could name every wall that ran out.
