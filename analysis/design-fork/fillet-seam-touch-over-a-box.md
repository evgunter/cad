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
