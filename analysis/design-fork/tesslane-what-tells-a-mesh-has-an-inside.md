# Design fork: what tells a reader that a mesh has an inside (PR 8233)

- Protocol: `docs/DESIGN-FORK-PROTOCOL.md` at `ddd201f411f`.
- Dispatched 2026-12-04T20:50Z by the TESSLANE orchestrator.
- Bytes (`od -An -N2 -tu1 /dev/urandom`): **68, 82**.
  - Arm byte 68 (< 86): THREE designers. Label byte 82: 82 mod 3 = 1, so the Fable designer is **B**; the two Opus designers take the other two labels in order.
- Designers dispatched concurrently 2026-12-04T20:52Z as background subagents of the orchestrator's session, identical prompts (designer.md by path; the problem file; the PR's checkout read-only): A = agent ab6dd960670613bc1 (harness model `opus`), B = agent a72abe073cfe2da0d (harness model `fable`), C = agent a822a09fe3a929df1 (harness model `opus`). Versions per the session's model list: Opus 5.5, Fable 5.2.
- The problem statement: `tesslane-what-tells-a-mesh-has-an-inside-problem.md` (no candidate cures; it describes what PR 8233 built as fact).

## First reports (recorded before any reconciliation; all three delivered by 2026-12-04T20:56Z)

| | answer | one line of argument | confidence | rejected the framing? | proposes changing ratified text? | tokens / tool uses / seconds |
|---|---|---|---|---|---|---|
| A | Stop reading signs. "Has an inside" is read on the mesh alone and exactly: closed, embedded (no two triangles meet but at a shared edge or corner), every point winds 0 or 1; in the STL writers, on the coordinates they write; `check_shell_signs`, `ShellSignError`, the rounding helper and `stl::solid_boundary` go; a new clause `[mesh.boundary]`. | The hollow rod's inside-out mesh crosses itself with every shell's sign right; sign readings stand in for "does not cross itself" and cannot be made to work under any role rule. | likely | y (the body's roles are not needed; the body adds nothing to "has an inside") | y (the `[mesh.winding]` bullet and the promise sentence, PR 7592's; the sentence PR 8233 added goes) | 113,529 / 18 / 152.9 |
| B | A volume read that asks no role: per solid, on the mesh alone, closed, each shell's volume resolved, exactly one shell positive, the solid's sum positive and resolved; `tessellate` stamps each patch with its shell and solid and the mesh with its δ; the STL writers take only a mesh that passed, by type; the door goes. The embedding read (crossing triangle pairs) is the whole answer and is to be measured first, built if an at-rest body crosses with every sum positive at an export δ. | The solid's sum is the fact the accepted sentence lacks; no sign read establishes an inside (the rod at δ 0.03 passes every read and admesh with its cavity through its wall, by arithmetic), so say "necessary, not sufficient" and measure before building the sufficient read. | likely (unsure on measuring first) | y (a property of the mesh, not of the mesh and its body; the body supplies only which shells make a solid; this is not the only valid body that will not export at a δ: `OverusedSide`) | y (the same two passages; the added sentence goes) | 181,234 / 30 / 421.7 |
| C | The same final state as A: the mesh winds every point 0 or 1, decided from the mesh alone and exactly (closed; no two triangles cross; each piece wound by the parity of its depth), on the positions as written; the STL writers take only a mesh that passed (a newtype the `stl` crate mints by narrowing and checking); the per-shell read, its allowance and the door go. | Per-shell sign is necessary and not sufficient (the rod's slivers wind −1 with both roles' signs right); the body's roles cost ε, a finished body and a certificate for a fact the question does not need; what refuses is a mesh at a δ, never a body. | likely | y (no fact about the body is needed) | y (the same two passages; the added sentence goes) | 112,321 / 13 / 198.0 |

Agreement on first reports: all three reject the body's roles, put the read on the mesh alone, put it at the STL writers by type (so Python is covered), remove PR 8233's door and its size rule, and change the two README passages. They differ on WHAT is read now: A and C the exact embedding read (sufficient); B the per-solid volume read (necessary only) with the embedding read measured first.

## Round 1 (2026-12-04, sent 20:59Z; each designer resumed and shown the other two's first reports whole)

- A: holds (the exact crossing read now). Took from C the checked type minted by narrowing to f32, and C's reading of the both-inverted case (it has an inside: the wall); took from B the `OverusedSide` precedent. Did not take B's sign read first, its stamps or its allowance. Tokens, total after round 1: 126,253.
- B: MOVED. Drops the volume-sum read, the shell and δ stamps, the allowance and "exactly one positive shell"; adopts the exact crossing read. New point: the read is asked of each SOLID's part of the mesh, not of the whole mesh (DESIGN `[topology.tiers]`: embedding is asked of each solid against itself; finished bodies may hold solids that touch or overlap; a split's two halves), so each patch still names its solid. Tokens, total: 196,465.
- C: holds. Took from B that the mesh carries its δ and the `OverusedSide` precedent; lowered "every finished body exports at some δ" to likely-but-unproven. Tokens, total: 124,112.

After round 1 all three recommend the exact crossing read on the mesh alone at the STL writers by type. One point of substance is left: whole mesh (A, C) or per solid (B).

## Round 2 (sent 21:01Z; each shown the other two's round-1 replies; the one point named, three small ones)
