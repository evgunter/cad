# M27, addendum (from the two designers the probe serves)

Fold these into the questions they extend. Where one cannot be answered in the time, list it as not answered with the reason; none of them replaces Q0 to Q5.

- **Q0+ (a pass as a walk over the record).** Can a sensitivity pass be a walk over the record's own evaluation (a method taking the `f64` evaluation and owning its tangents), with no second `Evaluation<Dual64>` existing at all? Are a node's operand bodies reachable as the SAME HELD OBJECTS the operand nodes hold (not equal numbers)? Does a dual step need anything that is not a node of the record: the guided profile elaboration (`ProfileLaneReplay`), parts entered per instance, the product's placed instances? Does a pass extend a part's evaluation as it extends the top document's, and does a lift read across that boundary?
- **Q2+ (inside a step).** A door's own internal finishes at a dual (a Boolean finishing its pieces) run with no record body to lower onto. Does any door read, inside a step, something only a finished operand would have given it, or a certificate the lift drops?
- **Q1+/Q2+ (what a step lowers when its result is not one body).** List the kinds: several pieces of a split, a measure's number, a value node, a family or a part. For each, what "lower onto the record's result" is.
- **Moves.** A finished body moved by an isometry stays finished without a gate. Is a bundle's move the record's moved body plus the moved tangent with no lift, and does the record hold the moved body?
- **The memo (DL2).** DL2 keys a dual node by both channels. What would a tangent's memo key be once the value channel is read from the record (the base node plus tangent bits)? Does reuse across passes survive?
- **Q5+.** Would the user's own `f64` evaluation still exist beside a base gated after the split, or would that base replace it?

## Second addendum: Q6, a tape (asked by both designers after the owner's question "why can't it be made correct by construction and needs a check?")

The check exists because a dual step recomputes the step's intermediate values. The one state both designers name in which nothing is recomputed: the `f64` build records, per step, every arithmetic operation with its operands (a tape), and a sensitivity pass pushes tangents through that record. Whether that is small or large is not known.

- **Read:** what does the kernel's recording scalar (`Probe`, and anything like it: a counting or tracing `Real`) record today: operations, or only decisions? Is any door already run at it in production or tests, and what does it cost there?
- **Measure (a counting scalar or a counter in the probe tree is enough; no tape need be built):** per step kind, over the tour and the dual corpus: the number of arithmetic operations a step performs at `f64` (by kind if cheap: add/mul, div, sqrt, transcendental), the number of value-reading decisions, and the step's result size (stored numbers). Totals per document, and the largest step. From those: the bytes a tape would hold per evaluation at 16, 24 and 32 bytes an operation, beside the bytes the evaluation's bodies hold today.
- **Measure if cheap:** the slowdown of the `f64` build with the counter on, as a floor for recording overhead.
- Say what a count cannot see (operations inside libm or the interval backend; arithmetic done on plain `f64` outside the generic scalar, with examples by name).

Report Q6 with the rest, or first if it is ready first: both designers are waiting on it.

## Third addendum (to Q6): what the two designers will decide the tape on

Both designers now say the inside of a step (a dual re-run with a check, or a push through a tape) is decided by numbers, and have stated thresholds before seeing any. Give them what the thresholds read:
- per step kind and for the largest step of each document: operations executed, and the step's output body's stored numbers (their ratio is one threshold: tape ≤ 10× the output body);
- bytes per recorded operation as you would count it (operation code, operand references, local partials), and the tape's bytes for the largest single step and for the whole build of the largest tour document (the other threshold: ≤ 2 GB);
- time: the plain `f64` build against the build with the counter on (a floor for recording), and today's ONE dual run of the same document (so that "one recorded build plus n pushes against n dual runs" can be estimated; mark it estimated);
- whether `Probe` runs the whole gated build today, escalation included, and what it logs;
- how many stored numbers of an `f64` body come from concrete-`f64` code that no generic scalar passes through (the offset fit is said to be one such module): by name, with what a dual does there today.
