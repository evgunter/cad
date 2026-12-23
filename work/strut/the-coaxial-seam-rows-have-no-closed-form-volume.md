---
id: the-coaxial-seam-rows-have-no-closed-form-volume
kind: issue
title: germ_circle_torus's coaxial seam row checks its ops only against each other by inclusion and exclusion, which a swapped classification passes
status: open
opened: 2026-12-05
priority: P3
cost: M
refs: [main-red-the-coaxial-seams-intersection-builds-where-it-pins-a-merge-escalation]
---


## Finding

`sweep`'s `germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc`
holds its five built ops to one quantity, `shared = va − vol(A − B)`:
- `A ∩ B` and `B ∩ A` against `shared`;
- the unions against `va + vb − shared`;
- `B − A` against `vb − shared`.

That check is not independent. `A − B` and `A ∩ B` keep the same faces
of `B` inside `A`, so `vol(A − B) + vol(A ∩ B) = va` for any split, right
or wrong. It catches a dropped, doubled or mis-split face, but not a
classification swapped consistently across the ops. The union and
`B − A` rows have the same weakness. Since PR 7941 the intersection
builds, and GREEN (`green/sweep-pins`) re-blessed it on this check.

## Owed

An independent closed form for `shared`. Both tubes are coaxial
surfaces of revolution over an angular window, so by Pappus `shared` is
the meridian lens area (the overlap of the two tube discs in the
meridian half-plane) times its centroid radius times the angle both tubes' windows share.
Assert every op against it.
