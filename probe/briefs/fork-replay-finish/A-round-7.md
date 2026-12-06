## For Ev

**Why Y needs a check.**
What Y gets by construction:
- each tangent holds the record's own body;
- the pass walks the record's own nodes;
- each step's inputs are the record's own numbers, lifted.

What it does not get by construction is the step's outputs. Forward-mode differentiation needs the value of every intermediate operation inside a step, and the record keeps only each step's result, not its intermediates. So the dual step computes those values again, and that they land on the record's numbers is determinism (same code, same input bits, decisions taken on values only), not construction. The check is where that second computation meets the record. This follows from what the record stores; more effort would not remove it.

**A check-free final state exists: the record keeps a tape.** (likely that it is coherent)
- Each `f64` step records, as it runs, every operation with its local partial derivatives: a linearization of the step, called a *tape*.
- A sensitivity pass multiplies its input tangents through the tape. No value is ever computed twice, and the branch taken is the record's own, because it is on the tape.
- *Makes true:* nothing is left to compare. The tangent is a linear function of the record's own computation, with no dual numbers at all.
- *Costs, as a final state:*
  - memory proportional to the operation count of every recorded step;
  - a tape-recording scalar under the `f64` build. It has to be the very build you display and certify; a separate taped build would again match the displayed one only by determinism, and the check returns.
- *Leaves possible:* nothing new at the type level. `Dual<Interval>` would need an interval tape.
- **Measurement that settles it:** tape size and recording overhead per step, over the tour and the dual corpus. Small means the tape is the better final state. Large means Y, with its check.

My recommendation moves from Y to "Y or the tape, by that number" (unsure which).

## For the orchestrator
- **Point 2: I sign row 4** as amended in `A-round-6.md` (likely).
  - What a typed kernel-family finding gives the caller: the other parameters' sensitivities still complete, and the report names the failure instead of crashing the session.
  - On PR 7700, Ev accepted a typed refusal for a kernel-defect state only while known causes stayed open. None is known here (0 differences in 6,175 comparisons), so row 4.
  - I can also sign B's typed form if Ev prefers availability; the text should then say which of the two Ev chose.
- The tape is the "recorder" B flagged as unsure on PR 5689 ("the kernel has a recording scalar that may be the start of one"). Ask the probe lane whether `Probe` records operations or only decisions before scoping the measurement.
