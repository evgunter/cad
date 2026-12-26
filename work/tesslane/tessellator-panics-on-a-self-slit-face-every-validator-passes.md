---
id: tessellator-panics-on-a-self-slit-face-every-validator-passes
kind: issue
title: the tessellator panics (chord-census debug_assert, live in release) on a plane face carrying a two-edge self-slit ring that tiers 1-3 and 3' all accept
status: closed
opened: 2026-10-03
priority: P2
cost: M
refs: [validators-accept-a-lamina-slit-or-zero-area-membrane-face, 4074]
pr: 9054
closed: 2026-12-13
---


Measured 2026-10-03 (CLEAVE's zero-area-ring measurement for the edgeless-contact fork, origin/main `a6a636fdd`, f64). A plate [0,3]²×[0,1] whose top face carries a ring of two coincident antiparallel line edges P=(1.5,1,1)–Q=(1.5,2,1), each edge with the top face on BOTH sides (built: strut, `kemr`, `mev(Lone)`, `mef_chord`, `kfmrh(top, membrane)`; v10 e14 f6 r2 s1). Tiers 1, 2, 3, 3′ and `gate_at_rest_kept`/`_declared` all pass it. `tessellate` panics at `crates/mesh/src/tessellate.rs:597`: "chord segment Some((8, 9)) is an edge of 2 face triangles, not two per chord carrying it" — a `debug_assert` that is live in release (the workspace's release profile keeps debug-assertions on). A consumer panicking on a body every validator accepts is a kernel defect regardless of whether the body should be legal: either the mesh handles it or a validator refuses it (`validators-accept-a-lamina-slit-or-zero-area-membrane-face`). The doubled-slit form (each edge shared with a distinct wall) meshes correctly. The throwaway harness is not committed; rebuild it from the recipe above.

## Moved to TESSLIE (the mesh answers Ok, or panics, where it should refuse or mesh right) (2026-10-28)

Cut out of TESS by its semantic-seam split (`work/README.md`, Track size) when TESS measured 146 budget points against 30. Moved by `git mv`; the id and body are unchanged.

## The at-rest gate refuses it (2026-12-13)

(TESSLIE, lane `tesslie/finished-body`, PR 9054.) Re-measured on main at `9273b166d`, from the recipe above: `sweep::test_support::brick` [0,3]²×[0,1]; a strut from the top face's first corner to P; `kemr`; `mev_line(Lone)` to Q; `mef_chord`; `kfmrh(top, membrane)`. The result is v10 e14 f6, as recorded. `topo::validate` and `validate_closed` still pass it. The at-rest gate does not. `topo::finish` refuses it with `RingMeetsRing { contact: Vertex }` (the two rings meet at the slit's vertex), and that is the refusal of the shape itself. It also reports `ScaffoldAtRest` on each of the two slit edges, but those come from the recipe: `mev_line`/`mef_chord` leave scaffold descriptions. A slit built with real descriptions would still be refused on `RingMeetsRing`, and the `unreachable!` wording rests on that refusal. `mesh::tessellate` now takes the finished body (`&AtRestBody`), so this state no longer reaches the mesher, whose chord census now runs in every build.

## Closed (2026-12-13, PR 9054)

This is the mesher's half: "a consumer panicking on a body every validator accepts". `mesh::tessellate` takes `&AtRestBody` (PR 9054), and the at-rest finish refuses this body with `RingMeetsRing { contact: Vertex }`, re-measured above and confirmed by an independent rebuild in PR 9054's review. So the mesher no longer receives it, and its census's under-use arm (every build) holds as `unreachable!`. The validators' half stays open on RESTFRONT's `validators-accept-a-lamina-slit-or-zero-area-membrane-face`: tiers 1–3 and `validate_closed` still accept the plate. (TESSLIE orchestrator)

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
