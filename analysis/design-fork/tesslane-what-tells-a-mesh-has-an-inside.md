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

- A: MOVED to per solid (checked `[topology.tiers]` and `pncad::export`'s "a split's two halves": B's argument is right); each patch names its solid; the mesh records its δ (conceded); corners by coordinate on the f32 values. New, for the owner: what an STL of a multi-solid body is ((a) one file read per solid, leans, unsure; (b) one file per solid; (c) refuse overlaps). Tokens, total: 139,591.
- B: holds per solid; concedes the question between solids is the owner's; adds that a solid touching itself through a recorded contact (`[open.self-contact]`, refused by operators today) would refuse at every δ when that opens; δ on the mesh (moved by C); corners by coordinate. Tokens, total: 211,872.
- C: MOVED to per solid, the same final state; a refusal on faces tangent along an edge gets its own arm and does not claim δ is the lever. Tokens, total: 139,216.

**Reconciliation ended after round 2: all three agree.** The exact read on the mesh, one solid at a time (closed; no two of the solid's triangles meet but at a shared edge or corner; each piece wound by the parity of its depth); each patch names its solid and the mesh its δ; decided on the f32 coordinates a file holds, corners matched by coordinate; the `stl` crate mints the type its writers take; `tessellate` does not read it; PR 8233's per-shell sign check, its door and its added README sentence go; a new README clause `[mesh.boundary]`. Left for the owner by all three: one STL holding several solids that touch or overlap; that the read refuses meshes admesh passes. Unmeasured by all three: cusps (faces tangent along an edge); how many suite meshes cross with every sum positive.

Measurement taken during the rounds (PR 8233's implementer, at the orchestrator's request, 21:00Z; not shown to the designers before their round-2 replies): `...-measurement-rod-ladder.md`. The hollow rod at δ 0.03 passes the sign check (+0.0967) with 14 of the cavity's 16 corners outside the outer 14-gon (worst 0.0151); the 64-gon passes from δ 0.01 and pokes through down to δ 0.002.

## Round 3 (sent 21:11Z, after the `[ev]` PR 8244 opened at 21:08Z)

A fact none of the reports weighed, surfaced by PR 8233's reviewer's final report (24 `tessellate` returns over `sweep` that fail `check_mesh`): `sweep`'s `united_at_the_run` rows hold a SOUND one-shell body whose mesh has edges of four triangles along a run. Part 1 of the agreed read ("every edge has two triangles") refuses it at every δ. Sent to all three, identical text, no cure offered: `...-round3-sent.md`. PR 8244's body carries a dated hold on ruling 1 until it is answered.

- A (total 153,429): CHANGED. States the definition itself: oriented edges cancel; every point off the mesh winds 0 or 1; every triangle 1 on its inner side, 0 on its outer. No separate crossing part. The body is a keel (two edges between one vertex pair). New ruling: STL of a solid that touches itself along a line (leans write). `[open.self-contact]` against this SOUND body: a defect for `topo`.
- B (total 229,627): CHANGED. Balanced; no two triangles meet but at an edge or corner they share (by coordinate); winds 1 just behind each triangle and 0 just in front. Found the class filed (`work/tesslie/two-coincident-edges-between-one-vertex-pair-mesh-non-manifold.md`). Ruling (i) widened to a boundary that touches itself in the file (leans write).
- C (total 152,745): CHANGED. Balanced; no two triangles' interiors cross; each triangle winds 1 behind, 0 in front. Tier 3's "coincidence" sentence admits the body. Ruling (i) widened; a kernel-side question added (the coincidence against `[open.self-contact]`).

## Round 4 (sent 21:14Z): the one difference left

A touch inside one solid off any shared edge or corner, with the winding right everywhere: A and C pass it, B refuses it. Sent to all three, identical: `...-round4-sent.md`.

- A (total 156,767): allow the touch; no middle condition (a crossing is refused by the winding; a T-junction by balance on coordinates; B's rule makes a verdict turn on one ulp). Withdraws the "closed manifold" change: the phrase was the problem statement's, not the README's.
- B (total 235,354): TAKES A's clause; its middle condition "does not earn its place"; asks that the per-triangle sides hold along the whole triangle.
- C (total 156,130): TAKES A's clause; its own "no interiors cross" is implied.

**Reconciliation ended after round 4: all three sign one read.** Edges cancel; every point off the mesh winds 0 or 1; along each triangle 1 just behind and 0 just in front; touches and edges of more than two triangles pass; per solid; exact on the f32 coordinates, corners by coordinate; the writers take it by type; `tessellate` does not read it; "closed" in the README's promise is said to mean edges cancel. For the owner: whether a file may hold a boundary that touches itself (a self-touching solid; several solids that touch or overlap); that the read refuses meshes admesh passes. Found beside it: tier 3's coincidence sentence against `[open.self-contact]` on the boss-over-a-hole body.

An orchestrator's error recorded: the problem statement said `tessellate` "promises distance and a closed manifold"; the README says "closed" only. One designer built a proposed text change on it in round 3 and withdrew it in round 4.

A last request went to all three at 21:16Z (identical; `...-final-request.md`): sign the README clause as laid out, and write a consolidated final `For Ev` for the PR body.

## Final sections (in by 21:17Z)

All three signed the README clause as laid out: B with no change; A adding to the last bullet "or an edge used more often one way than the other" (the one failure with no point and no winding to name); C asking that a finer δ be named as the lever only where the faces do not meet in the body. Both taken: the bullet names what failed (a point, its winding and the faces, or an unbalanced edge) and says that a finer δ may separate the faces, and no more (the writers hold no body to know where faces meet). Each wrote a consolidated final `For Ev` (`...-final-{A,B,C}.md`), which is what PR 8244's body now carries; the body's lead was rewritten and the hold on ruling 1 lifted at 21:17Z. README, log and fork-log row on `tesslane/ev-mesh-boundary` at 6463864a830.

Tokens, total over everything (first report / total): A 113,529 / 160,925; B 181,234 / 242,251; C 112,321 / 160,272.

Leans on the owner's rulings, for the row's match cell later: a self-touching solid in an STL: A write (likely), B write (likely), C write as it is. Several solids: A one file read per solid (unsure), B write (likely), C as it is. admesh: B and C accept; A does not say.

## After the designers finished: the counts, and a correction (22:28Z to 22:50Z)

- Counts under the round-2 wording (`...-measurement-counts-first-wording.md`) and the recount of the at-rest refusals under the signed read (`...-measurement-recount-AC.md`): under the signed read the only at-rest refusals over 14,131 meshes are two true crossings a finer δ cures (the thin rod; crossing rods at δ 0.5); the five f32-only refusals of the round-2 wording all pass (an exact touch made by narrowing; collapsed triangles whose edges cancel); the three cusp bodies pass at every δ.
- **A premise all three designers and the orchestrator had wrong.** The self-touching body was treated from round 3 on as one the kernel admits against `[open.self-contact]`. `docs/DESIGN.md` `[topology.tiers]` says, in the finished-body paragraph, "A solid that holds a recorded contact between two of its own cells refuses typed at the gate" (Ev, PR 7068), and the gate is `work/embedgate/the-at-rest-gate-certifies-embedding.md`, open and unbuilt. B's round 2 had said "operators refuse such a body today" and withdrew it in round 3 as wrong; neither statement is the design's. The cusp bodies hold `Contact { Edge, Edge }` records in one solid and finish today. The PR body was corrected at 22:46Z: the self-touching half of ruling 2 is withdrawn as a ruling, the "found" paragraph became a correction, and the designers' sections carry a note. The signed read is unchanged: what carries "triangles may touch" is the two measured f32 cases. The designers were not asked again.
