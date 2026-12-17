# Review brief: PR 9555 (extent_of keeps a wrapping hull unless a row spans a turn)

Read review-common.md first. PR: https://github.com/evgunter/cad/pull/9555, head 2075dd4f04. Read its body and comments. clearance.rs is EMBEDWALK's file, landed by EMBEDCHART at the user's ruling.

## What to check
1. **Soundness of the new drop rule.** A wrapping hull is now dropped only where a non-coordinate-line row spans a whole turn of a periodic axis by its own hull, or that hull doesn't certify. Before, any `wide` row dropped it. Is "a row whose own hull spans less than a turn cannot wind" true for every row kind (Box lift, Ends monotone, any other)? Look for a sequence of rows, each under a turn, whose loop still winds, and check whether the loop-closure reading catches it. Try to build a counterexample: an extent that is too small, so a cell past the true face reads as inside/outside wrongly.
2. **Downstream.** Check the claim that the only reader is chart_extent → face_extent → sheets, and that face_extent leaves a whole-turn periodic axis free. For the multi-row winding open loop, the result moved from Unknown to the turns hull plus free axes. Is that reading safe wherever Unknown used to send a pair to a refusal?
3. **Mutants.** Re-run at least the restored-`wide` and dropped-wraps mutants on the unit rows, and look for a surviving mutant of the turn test, such as `>=` vs `>`, or the period's tolerance.
4. **Measurements.** Spot-check the fat bar 265/0 and the notch witness on the head. The claims are that the topo lib door is ask-by-ask identical and that no Crosses or pinned refusal moved to Embedded.
5. **Rules.** No trailer; no identifiers; work/embedwalk/ untouched; census pins honest; docs match the code.

Report your findings to @parent, each with file:line and severity (blocker / should-fix / nit). Don't push to the PR branch, and don't comment on GitHub.
