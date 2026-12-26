---
id: the-splits-sector-wedge-reads-an-edge-at-its-chord
kind: issue
title: The split's sector wedge reads an edge's two faces at the edge's chord, not their extent
status: closed
opened: 2026-10-15
closed: 2026-12-26
priority: P2
cost: M
---


Filed by TANG U-lever (`tang/u-lever-the-wedge-is-levered-at-the-faces-extent`).

`splitting::rules::edge_wedge` asks whether the edge leaving a vertex
along `he` is a corner between its two faces
(`classify_dihedral(s_own, s_mate, p, extent, band)`, then
`enters_material` at the folded arm) with `extent = along.norm()`, the
edge's chord. Every other reader of an edge's wedge (check 4,
certification, the must-carry rule, the boolean's seam description and
joinability, the shared-rim routing) now levers it at the farther face's
extent (`topo::wedge_reach`). A short edge between large faces at a
small dihedral therefore reads Smooth here where those read it a corner,
and the sector takes the smooth arm for an edge tier 3 calls a corner.
Fix: lever at `crate::wedge_reach` of the edge's two faces (the edge is
certified at that point; a null scaffold keeps a typed refusal). No
fixture is known to reach the difference.

## Slate triage (2026-10-26, CLEAVE)

- Moved to HONEPAIR (`work/honepair/`) by `git mv`, id and body unchanged: the P2 track opened for one verdict decided on one margin at its own reach: rows that decide two margins one at a time, compose two readings, or lever a reading at the wrong extent. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

Moved from HONEPAIR to HONE on 2026-11-20, by `git mv`, when HONEPAIR merged into HONE: HONEPAIR held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONE carries.

## Read 2026-12-26 (nothing run)

The code no longer does what this row reports. `edge_wedge`
(`crates/topo/src/splitting/rules.rs`) takes its `extent` from
`crate::edge_wedge_reach(body, edge, band)`, not from `along.norm()`, and
passes it to `classify_dihedral` and, folded, to
`enters_material_at_reach`. Its doc comment says that this is the lever
tier 3's check 4 reads the edge at. That is the fix the row asks for, so
the next step is likely to close it. No fixture that shows the difference
was looked for.

## Closed

Read a second time on 2026-12-26 (nothing run). `splitting::rules::edge_wedge`
levers `classify_dihedral`, `spline_edge_smooth` and `enters_material_at_reach`
at `crate::edge_wedge_reach`, which is `wedge_reach` of the edge's two faces.
The chord is no longer read there. A null scaffold refuses typed earlier, in
the star's walk (`star::Departure::of`, `StarFault::NoCarrier`).
