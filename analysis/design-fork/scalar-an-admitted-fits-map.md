# Design fork: what a row map makes of an admitted fit

SCALAR, row `work/scalar/an-admitted-fit-is-a-pcurve-arm-of-its-own` (P1, H). That row's main question was ruled on `[ev]` PR 9208 (2026-12-14): an admitted fit is `Pcurve::Fitted(T::Admits<…>)`. This fork asks what is left inside it: `T::Admits` has no map, and code derives rows from rows. Protocol `01b2fbcb3f4` (`docs/DESIGN-FORK-PROTOCOL.md`).

The designers read a detached worktree at PR 9209's head `a17dc88fd3`, the admission at derivation that the unit builds on.

## Draw (2026-12-14T01:04:34Z)

- Byte 1: **112**. That is at least 86, so **two designers**.
- Byte 2: **208**, even, so **Opus is A and Fable is B**.
- Designer A: Opus 5.5. Designer B: Fable 5.2. Each is a subagent of the orchestrator session, read-only.
