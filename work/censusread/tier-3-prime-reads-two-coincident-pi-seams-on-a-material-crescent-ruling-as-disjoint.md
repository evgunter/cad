---
id: tier-3-prime-reads-two-coincident-pi-seams-on-a-material-crescent-ruling-as-disjoint
kind: issue
title: Tier 3' reads two coincident pi seams on a material-crescent ruling as disjoint: their wedges are half-planes at first order, and the crescent's side is second order
status: open
opened: 2026-12-07
priority: P2
cost: M
refs: [a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material, a-material-crescent-tangent-line-builds-two-coincident-cusp-edges, the-edge-edge-and-point-record-confirms-read-no-material-sides]
---

Filed by SPLICE (`splice/sense-free-coplanar-overlap`, PR 8706's fix pass), on the orchestrator's ruling.

## What

Two operands' walls tangent along a ruling, with the crescents beside it material in the result, owe two coincident cusp edges there (D1 tier 3, Ev's `[ev]` PR 5395; `crates/topo/README.md`'s material-wedge paragraph, and C4's `CuspEdgesMissing` where "a crescent both materials hold" is the body's defect). A body that carries each wall's own π seam on the ruling instead, plus an edge–edge record of the two, passes tier 3 and tier 3′.

Tier 3′ reads the two seams' material wedges through `census.rs` `ee_overlap_sides` and `line_wedges`, at first order. There a π seam's wedge is a half-plane, the two half-planes read opposite, and so the reading calls them disjoint. Whether they are disjoint is the crescent's side, a second-order fact the reading never takes. The same-solid line lane that does report `CuspEdgesMissing` (`census::sweep_same_solid_tangent_lines`, README's tier 3′ paragraph) takes faces sharing no edge, so a pair of faces each ending on its own seam on the line does not reach it.

## Witnesses

- PR 8706's aligned boss beside a holed plate (`sweep` `a_closed_conic_in_the_partners_face::a_boss_over_a_hole_by_pose`, aligned rows), `A ∩ B` and `B ∩ A`. The one-segment form carries `EdgeEdge(2v3, 4v1)`: `2v3` is the hole wall's own seam, both halves in face `9v3`; `4v1` is the boss wall's, both halves in face `4v1`. The body reads `OK SOUND` at its closed form `0.04π`.
- Main's `wedge_end_doors::a_nested_aligned_touch_answers_every_op`, `fat ∖ thin` (TANG's `a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material`, which names this gap under "Where to look").

## Owed

The census reads the crescent's side of two coincident seam edges on a tangent ruling one order down, as the face–face confirm reads a tangency's sides (`boolean::tangent_table_at_rest`), and refuses the material crescent (`CuspEdgesMissing`, or its own finding). Then the witnesses above go red at tier 3′, correctly, until the cusp form is built.

## Evidence: the tilted wall too (2026-12-22)

From HONEONE's `honeone/arm-two-reads-the-wedges`. The same first-order
reading reads a ruled wall tilted off another edge's sheet, not only one
tangent to it: `line_wedges` levers each sheet at the edge's length
(`wedge`, `strictly_inside`), so a cylinder wall the edge is a ruling of,
tilted by `α` with `K·z/L < |α| ≤ z/ℓ` (`ℓ` the wall's own lever,
`min(clear, ρ)/2`), reads decided either way though its arc is back
across the other sheet within `2ρα` of the edge. PR 9625 measured that
window for an edge in a face and kept that case on the chord reading;
for two coincident edges pass 5 has no chord reading. Arm 2 keeps
refusing a ruled line site between two solids for this reason
(`TouchSite::along_a_line`).

## Also: the embedding gate finds these bodies, late and unnamed (2026-12-24)

The at-rest gate refuses 21 more bodies of this form (`sweep::all
a_cylinder_through_a_hole_tangent_to_its_wall`). 12 of them, whose walls are
whole, spend all 65,536 cell pairs first and are then told only that the
question is undecided. `CuspEdgesMissing` here would say what is wrong, and
sooner.
