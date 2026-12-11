# Draw: a-volumes-sign-at-a-scalar-with-no-interval-lane

- Date: 2026-12-11 (bytes drawn at 21:01Z; recorded at 21:07Z, at dispatch).
- Protocol: `01b2fbcb3f` (`docs/DESIGN-FORK-PROTOCOL.md`).
- Bytes (`/dev/urandom`, in order): 2, 51.
- First byte 2 is below 86: three designers.
- Second byte 51 mod 3 = 0: **Fable is A; the two Opus designers are B and C.**
- Program: ONEROUND; the question is one of the re-posing census's (Q11; `work/oneround/site-rounding-charges-owed-a-re-posing.md`).
- Models as dispatched: A = Fable 5.2 (Agent tool, model `fable`), B = Opus 5.5 (model `opus`), C = Opus 5.5 (model `opus`). The harness's report of each agent's model is recorded with its first report.
- Dispatched by 21:08Z as background agents of the orchestrator's session, each with a private copy of `problem.md`: A = agent `aaa4f946297ae1da4`, B = agent `a9c86986fa88f41bf`, C = agent `ad8d44be7c22d2c66`.
- B's first report delivered by 21:12Z (saved as `round-1/B.md`, not read against the others until all are in; harness: 160,382 tokens, 37 tool uses, 210 s).
- C's first report delivered by 21:12Z (saved as `round-1/C.md`, not read against the others until all are in; harness: 157,762 tokens, 37 tool uses, 271 s).

## First reports (recorded 2026-12-11 21:17Z, before any reconciliation)

A delivered by 21:17Z (`round-1/A.md`; harness: 234,322 tokens, 49 tool uses, 445 s). B's first report: 160,382 tokens; C's: 157,762. None ran the crate.

Each row: answer; one line of argument; confidence; whether it rejected the framing; whether it proposed changing ratified text.

- **A.** There is no volume-sign read without an interval lane: the role read stops taking an optional certifying lane and becomes a per-scalar read on the value channel (shaped like `ScalarLanes`), the scalar's own interval re-derivation at `f64`, `Interval`, `Probe` and `Sym`, the base's read of the body's base values at a dual; structural doors measure in closed form and certify like every other door. `rounding_bound`, `ROUNDING_TERMS`, the lane-free arm and `SignLimit::Scalar` go. Argument: "no lane" is two things under one `Option` (a dual, whose value scalar certifies and whose decisions DL3 and DL5.3 already give to the base; a structural door that gives up certification with quadrature), neither a scalar lacking interval arithmetic. Confidence: likely. Rejected the framing: yes. Ratified text: `[geom-brep.face-anchored.bound]` retires (agent text); none of Ev's. Notes BOXFINISH's dispatched units (the piece sort at a dual on the value channel; the body map) own the dual half for one caller.
- **B.** The same final state: the role reader is bounded on a certifying scalar, its lane held by type; generic doors call it on `body.value_view()`; structural doors pass the lane as `certify` and keep closed-form measurement. Rejects "lane-free reads never decide" and "keep the bound at a dual". Argument: `certify: Option<T::QuadLane>` allows a `None` with no correct meaning for a decision; the sign of a cancelling flux sum is ill conditioned by nature, so it is exactly what is evaluated at `Interval`; today a dual build can refuse where its base certifies. Confidence: likely. Rejected the framing: yes. Ratified text: `[geom-brep.face-anchored.bound]` retires; `SignLimit`'s doc.
- **C.** The same final state by two changes: at a dual the sign is read on the value view by the base scalar's code (a role is a selection, DL5.3); the interval re-derivation becomes its own lane apart from quadrature, so a structural door reads its sign at `Interval`. Rejects the bare sum, always-refuse, and a dual-only closed-form path. Adds: do the `_structural` doors earn their place (no production caller), to be decided apart. Confidence: likely. Rejected the framing: yes. Ratified text: `[geom-brep.face-anchored.bound]` retires; one sentence for DL5.3 saying a role read is a selection.

**Agreement on the final state: yes**, on the first reports: every role is read off the interval re-derivation, at the value scalar; the stated bound, its count, the lane-free arm and `SignLimit::Scalar` are deleted; the structural doors certify. They differ in how the reader is typed (a per-scalar read, a bound on a certifying scalar with a body value view, a lane split in two), which the build and BOXFINISH's body-map unit settle. No reconciliation round. Not put to Ev: it applies D10, DL3 and DL5.3 as written and the principle of PR 8299, and the one README clause that goes describes the deleted bound (written by an agent's fix pass in PR 6505, commit `215165e60d`); so no fork-log row.
