# Design fork: what the embedding question certifies beside a corner that moves across a family

- Protocol: `docs/DESIGN-FORK-PROTOCOL.md` at 9269d104dfe.
- Statement of the problem: `briefs/design-moving-corner.md` at 8f89b69fc4c on `embed/w3-briefs`. All designers get the same statement.
- Draws at 2026-12-20T09:55Z:
  - arm byte 19 → **three designers**;
  - label byte 42 → (three: see below).
- Mapping (rule 3, three designers): 42 is not 255, and 42 mod 3 = 0, so **Fable 5.2 = A**. The two Opus 5.5 designers are **B** (the first dispatched) and **C** (the second).
- Dispatched concurrently, 2026-12-20:
  - A (Fable 5.2, configured `claude-fable-5-2`): `session_018u3gVFxiChakPSH28rYGLk`, 09:55:24Z;
  - B (Opus 5.5, configured `claude-opus-5-5`): `session_018u3gVKKfbaJYtXwJxKsdtH`, 09:55:27Z;
  - C (Opus 5.5, configured `claude-opus-5-5`): `session_018u3gVHxRPdAuFKJ7cBrimd`, 09:55:29Z.
