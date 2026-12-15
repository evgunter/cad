---
id: a-lofts-refined-arc-sub-walls-crease-between-their-sections
kind: issue
title: A loft of an arc refined at non-uniform breaks creases between its sub-walls between section rows, though every section's arc is smooth there
status: open
opened: 2026-12-14
priority: P1
cost: M
---


Filed by EMBEDSMOOTH (PR 9264), from Review B's M9.

## Measured

`crates/sweep/tests/degree1_loft_slabs.rs`'s
`an_arc_refined_at_non_uniform_breaks_lofts_at_degree_two_with_mixed_seams`
lofts three sections at v-degree 2 whose +x side is one circular arc
(bulges `tan(π/8)`, `tan 50°`, `tan 30°`, so one, three and two
sub-arcs), cut at `⅓`, `½` and `⅔` into four walls. In every section the
joints lie inside one smooth arc, so the walls meet G1 there. A probe
(finite-difference normals of the built walls, `u = 1` of one against
`u = 0` of the next, nine rows in `v`) reads:

- the seams close: the two walls' points coincide at every row (gap 0);
- at the section rows (`v = 0`, `½`, `1`) the two normals agree (0°);
- between them they do not: up to 4.65° on the seams at `⅓` and `⅔`
  (`v = 0.125`) and 3.4° on the one at `½`, while the across-seam
  `u` tangents turn up to 15.7°.

So the walls' rows meet G1 at the sections and crease between them: the
v-interpolation of each wall's net does not keep the across-seam
derivative ratio, which differs from section to section because each
section refines its arc at different end weights. That is a defect of
the loft's construction, not of the input: the user's arc is smooth in
every section.

## Effect

Tier 3 reads those seams `MixedDihedral` at their stations, so the loft
does not finish (`LoftError::NotFinished`), and the row is pinned to
that refusal. The refusal is correct for the body the loft builds; the
body is the wrong one.

## Owed

Build the sub-walls of a refined arc so they meet G1 along their seams
between sections as well as at them (a compatible refinement across
sections, so the seam's across-derivatives stay parallel as they
interpolate), then re-pin the row to build, with its volume.

