# Review: a bound answers only on the side that it bounds

Common brief: `briefs/reviewer-common.md`. Verification follows `docs/prompts/ci-and-merging.md`: run what can tell you something. The frozen head and the PR are in your prompt. Two other PRs wait on this one, so send your report as soon as its verdict and its MAJORs stand; what comes later goes in a second message.

Row: `work/scalar/an-upper-bound-past-the-band-is-told-as-a-definite-refusal.md` (P1). Implementer's brief: `briefs/a-bound-answers-the-side-it-bounds.md`; the decision it builds: `briefs/fork-bound/decision.md`, points 1, 2 and 4. Rules: `crates/geom-core/README.md` DL5.2; DESIGN `[scalars]`, `[tolerance.recourse]`, `[failure]`.

**In one line.** `Margin::bound` is gone. A decision on a bound alone holds two ends of the quantity and answers the sign on which both agree, and is otherwise one undecided, splittable escalation; "is a miss shown?" is another question with its own answer type.

**Known, and not to be bisected.** Three rows of `sweep`'s fast set are red here, or should be: `at_rest_pcurve_faces::{a_row_restated_a_whole_period_over_is_no_row, a_loop_moved_a_period_over_is_no_rows}` and `m5_pr6_pcurves::a_tampered_branch_is_refused_at_rest`. They expect a definite refusal, and the author has been asked to re-state them. `topo`'s seven re-stated expectations had not been re-run when the head was frozen.

## Claims to falsify

1. **No refusal is lost.** Whatever was refused before is refused now, definite or undecided. The dangerous direction is a caller that *swallows* an undecided answer, or reads it as another thing than a miss: trace each reader of the table's "Who reads it" column to its end, and look for one that the table does not name (`if let Ok`, `.ok()`, a match on `ResidualExceeded` that has another arm for the rest, tier 3's checks, `step-import`, `editor-core`'s refusal kinds).
2. **No definite answer is given on a bound alone any more**, and none that a bound does show was lost. `at_most` answers `Zero` only; `at_least` `Positive` only. Try the ends the wrong way round, a NaN end, an infinite one, both ends in the band's sliver, and `lo = hi`.
3. **At `f64` a passing decision moves neither its answer nor its record**, at each of the callers. `face_extent` and `require_junction_closed` went from two decisions to one, and `JunctionOpen` is retired: is anything that was `Zero` or `Positive` there undecided now, and does the area's upper end, rounded up where it was not, move a refusal?
4. **`TwoEnds::bare` records one verdict where it recorded one**, at `Probe`, `Interval` and `Sym` as at `f64`. The branch that asks the scalar and drops its answer (`let _ = asked.sign_within(against)`) says that it keeps the scalar's own count. Is that what it does, and is a verdict ever left in a log that contradicts the escalation beside it?
5. **`free_identity` proves what it proved**, and an identity's `Zero` is told apart from a bare zero of the ends. Its two ends in the sliver are *final*, where every other two-ended escalation is open. Is that right where the two ends come from a hull that shrinks with the box?
6. **`less_between` has no caller here.** Is it right for the first one, the volume's (PR 10920, `crates/topo/src/validate.rs`)? Its second end is read only where the first does not answer: can the two disagree in sign with neither in band?
7. **A caller at `f64` learns what to do.** An escalation's recourse talks about the tolerance and the size. For a row a whole period off its place, neither helps. What does a user read, and is the P2 row filed for it honest about that?
8. **The two rows filed** name what is left: `Margin::less` is one-sided (P1), and a wrong stated image is undecided (P2). Are the bands right?
9. **The rows would have caught it**: read `at_most` past the band as `Positive`; take the lower end alone in `between`; mark an escalation over ends final; let `decide_miss` answer `Shown` in band; swap `less_between`'s ends. And look at the expectations that were *loosened* and not re-stated: a row that takes either of two answers (`crates/topo/src/transform.rs`) pins neither.

The style lane is the other half. The doors are what every later author chooses among: is it plain from their docs which one a bound in hand wants, and is `upper_bound` plainly a step?
