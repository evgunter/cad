# Round 2: what the read door encloses

You are one of two designers on this question. Both first reports are beside this file, labelled `A.md` and `B.md`; yours is the one whose recommendation you wrote. Read both in full. `docs/prompts/designer.md` still binds you.

The two reports agree on the premise (the door encloses all five operations; the width starts at the aim's step, `edge_clearance`'s clamp and its chord over `sqrt(h²)`) and on ratified text (none changes; the work is READREACH's `sym/read.rs`). They disagree on the change:
- A: the door's exact method reads the box-resolved ("early") normal form instead of the plain one, and the decision read's depth limit (`signed::ENCLOSE_DEPTH = 8`) is lifted or made a work budget. Measured: the gap reads its constant at ±0.25/0.45/0.6; the walls still stop at ±0.1, on the top cap's turn (`[−4.71, 1.90]` at ±0.12, Invalid from ±0.15).
- B: an invariant at the first-order form's constructor `make` (remainder ≤ rad(range) + Σ|kᵢ|, re-centring on the range's midpoint). Measured: all six aims read at ±0.25 on `lined_brick`; the ±0.12 turn stop goes; next stops ±0.3 (cap turn, invalid value) and ±0.45 (edge gap, unmoved).

Answer, each in your own words:
1. **The two measurements.** Under A the walls stop at the turn at ±0.12; under B the ±0.12 stop goes. What explains that: does the turn's width come from the same step remainder, which B's invariant bounds and A's form does not reach? If you can, in under an hour, run the other's change on main `69edb32daf` (alone, and both together) on the same rows and report where each aim stops. Say which fixture and ε you ran.
2. **Whether one or both are needed, and whether they compose.** B leaves the edge gap stopping at ±0.45; A reads the gap's constant to ±0.6. Is A's change needed for this row (the row's closing test is six aims at ±0.25), or is it a separate, later reach for READREACH? Is B's invariant needed elsewhere than this row, and does it change any read the door makes today (a golden, a census count)?
3. **The invalid value at ±0.3 (B) / ±0.15 (A).** The door skips its form method for an invalid value (`held &&` in `read_in`). Is that this row's question, or the existing READREACH row `an-invalid-value-the-door-reads-defined-and-straddling-is-undecided`?
4. **Soundness.** A raises the stale `forms_early` cache when `Sym::param_over` moves a bracket. B gives a one-line proof of its invariant. Check the other's: is B's proof right where `v` is itself the intersection of the form's range with the operation-by-operation interval, and is A's cache point real in the door's path today, or only under A's change?
5. **Cost.** Ev's worry on PR 7852 was "compute time might be prohibitive"; the door's bar there was ≤1.1×. What does each change cost per ask, and on which asks does it run?
6. **What moved you**, and whether your own earlier argument has been answered. Say plainly if your recommendation is unchanged, and why.

Report as before, to the orchestrator with `send_message`, `## For Ev` first (unsigned; it names no model and no lane), then `## For the orchestrator`. At most 120 lines. Push nothing.
