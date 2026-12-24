---
id: validators-accept-a-lamina-slit-or-zero-area-membrane-face
kind: issue
title: no validator refuses a zero-thickness self-slit in one plane face or a zero-area two-edge membrane face; both pass tiers 1-3 and 3' and break consumers
status: closed
opened: 2026-10-03
closed: 2026-12-24
priority: P2
cost: M
refs: [tessellator-panics-on-a-self-slit-face-every-validator-passes]
---


Measured 2026-10-03 (same measurement as `tessellator-panics-on-a-self-slit-face-every-validator-passes`). Two hand-built states pass tiers 1, 2, 3, 3′ and the at-rest gate:
- **a3, a self-slit:** a plane face carrying a two-edge ring of coincident antiparallel edges where each edge has that same face on both sides — a zero-thickness crack in one face (κ_rel = 0), which #131's rule treats as a lamina wedge to refuse at check 4. The tessellator then panics on it.
- **a2, a zero-area membrane face:** a 2-gon face of zero area bounded by two coincident antiparallel edges, on the parent face's surface. The tessellator refuses it (`Triangulation`), `union` refuses it (`NonMaximalFaces`).
No check compares ring against ring, and nothing rejects two coincident distinct edges sharing both vertices whose faces make no legal wedge. NOT the doubled-slit form #131 legalises (each edge shared with a DISTINCT other face, wedge 2π, as in a declared tangent kiss) — that one must stay legal. Owner likely RESTFRONT (validate.rs); check 4's wedge rule (#131 lamina arm) is the natural home.

## The at-rest gate refuses it (2026-12-13)

(TESSLIE, lane `tesslie/finished-body`, PR 9054.) Re-measured on main at `9273b166d`, from the recipe above: `sweep::test_support::brick` [0,3]²×[0,1]; a strut from the top face's first corner to P; `kemr`; `mev_line(Lone)` to Q; `mef_chord`; `kfmrh(top, membrane)`. The result is v10 e14 f6, as recorded. `topo::validate` and `validate_closed` still pass it. The at-rest gate does not. `topo::finish` refuses it with `RingMeetsRing { contact: Vertex }` (the two rings meet at the slit's vertex), and that is the refusal of the shape itself. It also reports `ScaffoldAtRest` on each of the two slit edges, but those come from the recipe: `mev_line`/`mef_chord` leave scaffold descriptions. A slit built with real descriptions would still be refused on `RingMeetsRing`, and the `unreachable!` wording rests on that refusal. `mesh::tessellate` now takes the finished body (`&AtRestBody`), so this state no longer reaches the mesher, whose chord census now runs in every build.

## Closed (2026-12-24, tracker clean-up): fixed

The at-rest gate refuses both shapes. PR 9054 measured the self-slit refused as `RingMeetsRing`. The membrane lies on its parent's surface across a shared edge, which is the pair the Boolean refused as `NonMaximalFaces`; tier 3's check 12 now asks the same question at rest (read in the code, not re-measured). Tiers 1 and 2 still pass them, as construction states.
