# Design fork: moving a record between scalars (the three spellings)

- Row: `work/boxfinish/a-scalar-crossing-has-three-spellings-and-method-syntax-picks-the-one-that-carries.md` (filed by PR 8523's fix pass; P1, M, design).
- Protocol: `01b2fbcb3f4`.
- Drawn 2026-12-13T01:32Z, two `/dev/urandom` bytes: **154, 156**.
  - First byte 154 (not below 86) → two designers.
  - Second byte 156 (even) → Opus is **A**, Fable is **B**.
- Brief: `probe/briefs/designer-scalar-crossing.md` @ `a1a27d7cc0b` on `boxfinish/briefs`, the same for both, the problem only.
- Dispatched concurrently 2026-12-13T01:32Z, the same prompt but for the title's suffix:
  - **A**: `session_013QoYWYkwKLaGGn6doTmXkQ`, configured `claude-opus-5-5`.
  - **B**: `session_013QoYWYFQ4RLe18XdhXeG77`, configured `claude-fable-5-2`.
  - Served models to be read from `get_session` when each reports.

## First reports (recorded before any reconciliation)

- **A**, 2026-12-13T01:39:53Z (7 min after dispatch), `round-1/A.md`. `get_session` at 01:41Z: last served `claude-opus-5-5`; the harness reports no usage figures yet (the session's turn had not closed).
  - Answer: a crossing is two operations, each with one door: the projection to the value channel (a dual to its base; the derive with its lift parameter removed; the value view and the copy-out are both it) and the inclusion of f64 into a lane scalar (sealed by a list of targets, no closure). No door carries a certificate across scalars, by type: the approximating surface's offset certificate becomes `T::Carries` like every other. The inherent `map_scalar` stops being a public door; pointwise rewrites get their own names.
  - One line of argument: "three spellings" mixes direction (forget against include) with carry against re-earn, and the second is not a property of a crossing at all (the carrying doors are same-scalar isometries).
  - Confidence: likely. Rejected the framing: yes (two distinctions, not three names). Ratified text: none changed; DL3's "the one scalar map" kept and sharpened.
