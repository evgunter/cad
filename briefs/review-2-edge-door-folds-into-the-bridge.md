# Review brief: the edge door folds into the certify bridge (PR 9142), on the fix head

- **PR** 9142, branch `scalar/edge-door-folds-into-the-bridge`. The FROZEN HEAD is named in your prompt (the fix pass's head).
- **The claims to falsify** are those of `briefs/review-edge-door-folds-into-the-bridge.md` @ `428b1e0e23`. Read that brief in full: its claims, context and pointers all hold, at this head.
- **Tier:** a full review of the **whole unit** against main, not only the fix pass's delta.

## The adjudicated findings whose fixes you confirm

An earlier review of this unit ran on head `2072dbd86`. Every finding below was accepted, and the fix pass reports how it took each one; that report is the PR comment from the implementer on 2026-12-13 at 11:03Z. Confirm each fix, or show it is not made. A fix that moves a finding elsewhere is not made.

1. **MAJOR, demonstrated: the closure red was this PR's.**
   - The mint's stated analytic read ran before the endpoint pins, so on the at-rest `Chart` seam edge over a box (sweep `a_boxed_motion_moves_a_finished_body`, fork 259 item 2) the finding moved from `Escalated { check: EndpointStart }` with the box recourse to `Incidence(Undecided)` with "move the geometry".
   - **The fix:** the stated read goes back into the certify half, after the pins. Confirm that the finding is the base's again, at the default ε and at 1e-12, on both motions.
2. **MAJOR: the mint read certification, at a dual too.**
   - `stated_analytic_read` called `crate::read_incidence`, which is certification, inside the mint, and the README and `MintedEdge::of`'s doc called that read the mint's.
   - **The fix:** the mint reads no sample and nothing certifying, at any scalar. Confirm it by tracing every call the mint makes, not by reading its doc.
3. **MINOR, demonstrated: two guarantees were unpinned.**
   - The first guarantee is that the mint ends no spline read; the mutant that ended none was green.
   - The second is that a dual's reattach runs nothing.
   - The earlier review's row is on `scalar/review-edge-door-r1` @ `e48317e1`. Confirm that it is ported and that it goes red under its mutant.
4. **MINOR: a spline net's sampled read was doubled per certification** (5–9% at `f64`, 17–34% at `Interval`). Confirm the read now happens once.
5. **MINOR: the body's roster of readers of the endpoint kind missed `topo/src/validate.rs`** (`certify_undecided`, `classify_certify`).
6. **NOTE: the copy-out follow-up goes to P2,** naming its sites and the reader that PR 9108's merge has to pick.
7. **NOTE:** dropping `StatedSpan::at_a_door` from the engine's errors is safe. There is nothing to fix; check that it still holds at this head.

The fix pass also reports these, beyond the findings:
- one home for "end only a definite read" (`read_net_bound`);
- the four certifying entries filed at P3;
- `TangentTransport::uncertified` deleted;
- a doc sentence on `attach`'s `kept`.

Check each against the code.

## What to send

Use the verdict ladder and finding format of `briefs/reviewer-common.md`. Say which of findings 1–7 are confirmed fixed, and list separately anything you raise that the earlier review did not.
