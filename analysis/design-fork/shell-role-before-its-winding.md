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
