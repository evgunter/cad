# Design fork: how a tangent intersection edge's touch is read over a box, where the separation is zero at every member

- Row: `work/select/a-boxed-fillets-tangent-seam-refuses-its-touch-hull-at-the-extrude-door.md` (claimed for BOXFINISH by the fillet-seam unit; its lane's trace is on `boxfinish/fillet-seam-touch-hull` @ `b8bcd5c384`).
- Protocol: `e4f7f90fbd`.
- Drawn 2026-12-20T10:05:44Z, two `/dev/urandom` bytes: **79, 244**.
  - First byte 79 (below 86) → three designers.
  - Second byte 244 (not 255) → 244 mod 3 = 1 → Fable is **B**; Opus is **A** and **C**.
- Brief: `probe/briefs/designer-fillet-seam-touch.md` on `boxfinish/briefs`, the same for all three, the problem only (the lane's two options withheld).
- Brief commit: `7fd8cbb236`.
- Dispatched 2026-12-20T10:06Z, the same prompt but for the title's suffix:
  - **A**: `session_013QoYWW24aFwCfcCgu6z5Bw`, configured `opus` (Opus 5.5), created 10:06:25Z.
  - **B**: `session_013QoYWWhtDAACkE1MPs9h87`, configured `claude-fable-5-2` (Fable 5.2), created 10:06:26Z.
  - **C**: `session_013QoYWUUD8TMFqQ7U2dSpeN`, configured `opus` (Opus 5.5), created 10:06:28Z.

## First reports (recorded before any reconciliation)

- **B**, 2026-12-20T10:20:39Z (about 14 min after dispatch). Kept off-tree until A's and C's are in.
  - Answer: the touch's between-samples margin is returned at the build's scalar and carries a free identity: the edge curve, its parameter free, substituted into both surfaces' implicit equations. Where both are the zero form, the touch is decided `Zero` at any width. The reader stays as it is.
  - One line of argument: the margin leaves the build's scalar on its way to the decision (`tangent_touch_limb<T>` returns `Interval`), so E12's symbolic tier is never asked; the witness bound on the same quantity already carries its identity.
  - Confidence: sure on direction, likely on the identity's form. Rejected the framing: yes ("the loss is in the reader": the reader cannot recover a dependence once one parameter is two intervals). Ratified text: yes. Fork row 204 (PR 5728) gave the free identity to limb 2 alone, so adding the touch is a question for Ev; C7 gains one sentence; E12 unchanged.
  - Measurement it took (scratch, removed): with the identity a sum of squares of two `free_residual`s, the closing test passes at h = 0.01 and 0.1.
- **A**, 2026-12-20T10:22:03Z (about 16 min after dispatch).
  - Answer: the touch gets the same symbolic identity limb 2 has: `Σᵢ Rᵢ(t)²`, each operand's implicit form with the carrier composed in and `t` free. One function writes the on-surfaces form for limb 2 (one operand) and the touch (two). `tangent_touch_limb` returns `T`. The numeric channel is unchanged.
  - One line of argument: the touch is limb 2's sibling, and fork row 204 already met this defect at limb 2 and ruled it E6/E12 applied; the touch never got the door.
  - Confidence: likely. Rejected the framing: partly (the trace is right and stronger than the row's "likely source"). Ratified text: no decision changes; C7 gains one descriptive sentence; the gate header and the door's doc are agent text.
  - Measurement it took: probe patch; the closing test passes at h = 0.01 and 0.1, all 16 touches `Zero`; geom-brep's 113 tangent tests green.
- **C**, 2026-12-20T10:41:21Z (about 35 min after dispatch).
  - Answer: the same final state as A and B. The touch's identity is the sum of squares of the two residuals limb 2 forms; one function forms each (carrier, surface) identity for both callers; the door gets two callers; the rule becomes "identity zero implies margin zero".
  - One line of argument: the touch returns a bare `Interval`, so it never reaches the symbolic tier; a measured bound can be decided `Zero` only by an identity attached by the code that formed it.
  - Confidence: likely. Rejected the framing: yes, one level down (the touch bypasses the scalar entirely). Ratified text: no decision changes (row 204's one-caller restriction was a designer's condition, not Ev's); C7 gains one sentence.
  - Measurement it took: probe; the closing test passes; 187 geom-brep `tangent|touch` tests pass. Flagged pre-existing: `sweep` `a_cone_apex_meets_a_vertex::an_hourglass_touches_at_the_apex_alone` fails on main `d86c590da1`.
- **Agreement on the final state: yes, all three.** The touch's between-samples margin is returned at the build's scalar and carries the carrier-on-both-surfaces free identity. One function forms it for limb 2 and the touch. C7 gains a descriptive sentence; the gate header and `Decide::free_identity`'s doc move to "identity zero implies margin zero". One open point for the unit, raised by B and C: whether the join is one sum of squares or two zero tests (a `sqrt` atom can let a sum of squares vanish without its terms vanishing; it bears on limb 2's existing span join too).
- Provenance checked by the orchestrator: fork row 204 in `docs/DESIGN-FORK-LOG.md` reads "Not a new decision: Ev (2026-10-27) 'it should already say in DESIGN.md that things are supposed to be correct to within epsilon everywhere'; ruled by the orchestrator as E6/E12 applied". The limb-2-only restriction is the implementing PR's text (the gate header).

## Outcome

Decided without an `[ev]` PR: all three designers agree in round 1; no ratified decision changes (E12 applied, as row 204 was), and C7's added sentence describes the change. Per the protocol's rule 1, this is not a row. The unit is the held `boxfinish/fillet-seam-touch-hull`.
