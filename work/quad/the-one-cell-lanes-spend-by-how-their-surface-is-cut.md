---
id: the-one-cell-lanes-spend-by-how-their-surface-is-cut
kind: issue
title: the lanes that read a face as one cell (rotational, trimmed, spiric, rational rim) spend what a measurement asks by how their surface is cut into faces
status: open
opened: 2026-11-29
priority: P2
cost: H
---



## What

`[tolerance.measure]`: what a measurement spends "depends on what it asks
and on the geometry, never on how its surface is cut into faces".
`the-measurement-spends-a-question-budget-widest-first` builds that for
the rectangle lanes: a face on `geom_brep::props::quad::nurbs_patch_face_cells`
is refined per knot-span cell, so a patch whole and as its tiles spend
alike (`crates/topo/tests/a_conic_torus_whole_and_as_tiles_spend_alike.rs`).

Every other lane is read as ONE cell (`topo::props::FaceState::Quad`,
`FaceRun::units`): the rotational lane (`rotational_cut_face_rounds`), the
trimmed lane (`trimmed_patch_face_rounds`), the spiric and rational-rim
rim lanes (`spiric::rim_face_rounds`). Their rounds are face-wide, so:

- a face cut into two faces of the same lane is ranked as two units
  where it was one, and a step refines each half's whole face;
- their round 0 is itself cut-dependent: the rotational and rim lanes lay
  `EDGE_INIT_PIECES` pieces per trim EDGE, so an edge split in two reads
  twice the pieces at round 0.

Owed: a cell decomposition for each of these lanes whose cells are a
function of the geometry alone (per trim span, per chart span), or a
statement in `[tolerance.measure]`'s companion page of which lanes the
promise covers.

Signed: (QUAD lane, `quad/widest-first`)

## Evidence: order-dependent volumes

The round-0 cut-dependence shows up as fold-order-dependent volumes
(`quad/slab-volume`, 2026-12-14). In
`crates/editor-core/tests/union_fold_face_face_touch.rs`'s slab rows,
the union's rod-wall piece is bounded by 6 edges in the "plate, rod,
slab" order and by 7 in the others. It reads 288 work units at round
0 instead of 336, with a flux pad of 2.39e-5 instead of 2.97e-6. The
whole surface meets `pinned_resolution` at round 0 in every order, so
nothing refines. The volume midpoints then differ by 1.2e-7 between
orders (17.3190654184 and 17.3190655386 against the closed form
17.319065545842), each inside its own bracket. The rows now ask the
comparison as a predicate and settle in every order. The order
dependence of the midpoint at a fixed resolution is what remains here
(closed row
`a-plate-rod-slab-unions-volume-reads-1-3e-7-off-its-closed-form-since-widest-first`).
