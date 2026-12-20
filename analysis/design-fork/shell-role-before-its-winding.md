# Design fork: whether a shell's signed volume may answer its role before its winding is checked

- Row: `work/boxfinish/a-shell-whose-rays-read-nothing-takes-its-role-off-its-own-volume-so-a-wrong-sense-cavity-can-pass-check-10.md` (its 2026-12-20 re-take section states the question).
- Protocol: `e4f7f90fbd`.
- Drawn 2026-12-20T08:16:25Z, two `/dev/urandom` bytes: **100, 71**.
  - First byte 100 (not below 86) → two designers.
  - Second byte 71 → 71 odd → Fable is **A**, Opus is **B**.
- Brief: `probe/briefs/designer-shell-role.md` on `boxfinish/briefs`, the same for both, the problem only.
- Brief commit: `3ba381c804`.
- Dispatched 2026-12-20T08:17:59Z, the same prompt but for the title's suffix:
  - **A**: `session_013QoYWVBovgG3FaRqdiBoEi`, configured `claude-fable-5-2`, created 08:17:59Z.
  - **B**: `session_013QoYWWXvBjaEUyA5c3P8Ra`, configured `opus` (Opus 5.5), created 08:18:01Z.
- A fixture probe (a wrong-sense shell with every aimed ray set aside) is dispatched concurrently to an implementer; its result goes to the designers only as a measurement.

## First reports (recorded before any reconciliation)

- **A**, 2026-12-20T08:27:07Z (about 9 min after dispatch). Kept off-tree until B's is in.
  - Answer: leave the role reader and its volume attempt; close the hole at check 6, which skips spline faces, by reading a spline face's sense bit against its loop winding (the chart's signed-area sign), as it does for the other surface families.
  - One line of argument: a ray reads the first face's sense bit and a spline volume reads the windings, so the two attempts read the two encodings of one fact, and only a face where the encodings disagree can part them; check 6 is the check for that, and it has a hole.
  - Confidence: likely. Rejected the framing: yes (the volume does not read orientation against geometry; both read orientation). Ratified text: none changed under its answer (it argues the README's sense paragraph against deriving the bit).
  - Measurement it took (main `69edb32daf`): of the 15 non-empty subsets of the fixture's four spline walls flipped through the sense door, 3 are accepted by `topo::finish` with every ray reading (walls 1, 3, and 1 and 3).
- **B**, 2026-12-20T08:27:30Z (about 9 min after dispatch). `round-1/B.md`; A's now committed beside it as `round-1/A.md` (both summaries; the verbatim reports are in the orchestrator's transcript).
  - Answer: keep the side reader, rays first and the volume last; the volume may answer a role. Check 6 falsifies every face's sense bit against its traversal, spline faces included, by the sign of the loops' signed area in the chart (the Green form the flux lane integrates). Retire the row into RESTFRONT's spline sense-gate row under P1.
  - One line of argument: both readings take the Jordan side and pair it with one of a face's two orientation encodings, so a disagreement is a face's defect and belongs to the per-face gate, not to the role reader or check 10.
  - Confidence: likely. Rejected the framing: yes. Ratified text: none changed (an optional clarification of the README bullet on sense-invariant consumers).
  - Measurement it took (main `69edb32daf`): the one-wall flip accepted at walls 1 and 3 (volume 135), refused at 0 and 2; every flip of two or more walls refused.
- **Agreement on the final state: yes.** Both: the side reader stays; check 6 reads spline faces by the chart's signed-area sign against the bit; the row folds into the RESTFRONT row at a higher band; the same alternatives lose for the same reasons; both measured the same three accepted bodies independently. They differ only in detail (B names check 4's wedge arm as also silent beside splines, and the STEP-import route; A names stale text).

## Outcome

- No reconciliation round: the designers agree. Neither proposes changing ratified text, and every alternative loses on an argument both state. The orchestrator therefore decides it without an `[ev]` PR (`memories/orchestration-model.md`: a faithful elaboration of ratified text, DESIGN "Orientation is one rule"), logs it, and dispatches the unit. Under the protocol's rule 1 a fork not put to Ev is not a row, so this record is the whole of it; the draw stays here.
