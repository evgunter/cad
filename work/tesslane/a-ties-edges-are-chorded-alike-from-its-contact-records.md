---
id: a-ties-edges-are-chorded-alike-from-its-contact-records
kind: issue
title: the two edges of a tie are chorded independently, so a face holding both reads its sides from where two chains fall
status: open
opened: 2026-12-10
priority: P2
cost: H
refs: [8836, tessellate-takes-the-finished-body]
---


Filed by the TESSLIE orchestrator (2026-12-10) from the two designers' weighing of `two-coincident-edges-between-one-vertex-pair-mesh-non-manifold`; decision (3) of the `[ev]` PR 8836, parked on Ev's answer.

A *tie* is where a body touches itself through distinct entities, on a contact record. Once the chord pass stops chording two edges between one vertex pair to one segment (`tesslie/tie-ids`), each edge of a tie is still chorded on its own: its own count and its own points. A face holding both edges (a ring or slit of zero area) must give each triangle the ids of the edge on its own side. Where the two chains are bitwise one, the planar lane's directed-sector rule (`planar::Pinches`, which `trimmed` also calls) decides it from incidence. Where they differ, by distinct carriers up to ε apart or by different counts, the side is read from where two chains fall. That is the likely mechanism behind the curved ring's `MismatchedWinding` before the split stopped building it. One designer gives the other cause: two polygons inscribed in one arc cross between their points. Neither was traced.

Owed:
- Chord the edges of one tie alike, reading the tie from the body's edge–edge contact records, never from a shared carrier or vertex pair. A circle cut at two vertices is two arcs on one carrier between one vertex pair, and is no tie.
- It needs `tessellate-takes-the-finished-body`, since the records live on the finished body.
- Open detail, to settle by measurement: one shared set of positions, or one shared schedule with each edge keeping its own positions.

Not reachable on main as filed: the straight keel ring's chains coincide bitwise, and the curved ring is refused at its tie (`TieRefused::CurveAlike`). It becomes owed when HELDRECORDS lifts that refusal (`work/heldrecords/the-splits-curved-slit-records-are-pinned-nowhere-while-tier-3-refuses-the-tie.md` and its neighbours), and should land before or with the lift. Band P2 until then; re-band P1 if the lift is dispatched first.

## Ratified (2026-12-10)

Ev on PR 8836: "i think this is good!" `[mesh.ties]` is in `crates/mesh/README.md`, and this row is open.

## What this row retires (2026-12-12, PR 9046 review)

PR 9046 reads a tie from where its two chains fall, as an interim, because `tessellate` takes `&Body`, which holds no records. `tessellate::tie_chains_apart` reads `Eps::dominates` on the body's chord-point gaps after the census refuses, to choose between a typed refusal, `TessellateError::TieChainsApart` (pncad-py tag `tie_chains_apart`), and a panic. `[mesh.ties]` rules out reading the tie from where the chains fall. Once this row chords a tie's edges alike from its contact records, a tie's chains are one by construction, so the variant, its tag and the ε read retire with it.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
