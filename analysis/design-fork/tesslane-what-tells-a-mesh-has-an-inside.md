# Design fork: what tells a reader that a mesh has an inside (PR 8233)

- Protocol: `docs/DESIGN-FORK-PROTOCOL.md` at `ddd201f411f`.
- Dispatched 2026-12-04T20:50Z by the TESSLANE orchestrator.
- Bytes (`od -An -N2 -tu1 /dev/urandom`): **68, 82**.
  - Arm byte 68 (< 86): THREE designers. Label byte 82: 82 mod 3 = 1, so the Fable designer is **B**; the two Opus designers take the other two labels in order.
- Designers dispatched concurrently 2026-12-04T20:52Z as background subagents of the orchestrator's session, identical prompts (designer.md by path; the problem file; the PR's checkout read-only): A = agent ab6dd960670613bc1 (harness model `opus`), B = agent a72abe073cfe2da0d (harness model `fable`), C = agent a822a09fe3a929df1 (harness model `opus`). Versions per the session's model list: Opus 5.5, Fable 5.2.
- The problem statement: `tesslane-what-tells-a-mesh-has-an-inside-problem.md` (no candidate cures; it describes what PR 8233 built as fact).
