# Design fork: a kept crossing's place along a region leg (SCALAR)

- Row: `work/scalar/a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone.md` (P1; filed on PR 9176's branch, its finding 5).
- Protocol: `docs/DESIGN-FORK-PROTOCOL.md` at `01b2fbcb3f4`.
- Draws, 2026-12-14T02:44:45Z, two `/dev/urandom` bytes: **3, 224**.
  - First byte 3 < 86: **three designers**.
  - Second byte 224 (not 255), 224 mod 3 = 2: **Fable 5.2 is C**; Opus 5.5 are A and B.
- **Dispatched**, about 02:48Z, concurrently, as local general-purpose agents, with the same statement (`problem.md`, beside this file) and `docs/prompts/designer.md` by path:
  - A: Opus 5.5 (model `opus`), agent `ace6a39109b73d563`;
  - B: Opus 5.5 (model `opus`), agent `ab03b6536d98f3e8d`;
  - C: Fable 5.2 (model `fable`), agent `af4804322acea6575`.
  Each writes to its own directory under `~/.local/share/cad-work/scalar-fork-leg-r1/` and is forbidden the others' directories, `analysis/`, and the lane's item file (which sketches fixes).
- Correction: the dispatch was at about 02:45Z (the clock read 02:46:18Z just after), not 02:48Z.
- **First reports.**
  - C delivered (agent's own write): 161,475 tokens, 24 tool uses, 249 s.
  - A delivered: 248,257 tokens, 45 tool uses, 625 s. The harness refused A's file write ("subagents should return findings as text"), so the orchestrator saved A's report, as returned, to `A/report.md`.
  - B: pending.
