---
id: two-distances-each-within-the-band-let-a-pair-cross-by-twice-it
kind: issue
title: Where both faces stand off the separator, each concedes its own distance within ε, and the pair may cross by twice it
status: open
opened: 2026-12-24
priority: P1
---


## Finding

`crates/topo/README.md` ("A side is read at the order of contact") gives a pair of cells two allowances. The most by which the rest can win "is one distance, and is conceded within ε", and "the error of the shared vertex or edge itself is held within ε separately".

Most readings meet it, because one face lies on the separator and only the other stands off it. In these both faces stand off, each distance is decided within ε alone, and the two may fall at one point. So the two faces may cross by up to 2 ε and be certified. Read off the code of `crates/topo/src/injective.rs`, and not measured: no body is known to cross so.

| Reading | On | The two distances | At one point? |
|---|---|---|---|
| The tie's plane, the faces on its opposite sides (`tied_parted`, `tied_side`, `tied_curve`) | main and the gate | Each face's own tied edge off the plane, over its whole run in the cell | Yes, near the vertex, where the two edges have not yet parted |
| A collapsed side at order two (`parted_at_collapse_two`) | the gate alone | Each cell's depth past the plane. Its doc argues that they are never summed, since each cell is held to its own side; that does not bound how far the two overlap | Yes, where the two headings lean opposite ways off the plane. Where they are exactly one heading, one cell alone dips |
| A straight-angle or horn corner (`bends_onto_face`), then any separator | main and the gate | The strip of the face that the presentation drops, within the depth, and what the separator concedes | They can lie at one place. The strip is measured along the face and the other across the separator, so they do not add as lengths |

The rim's cylinder (`rim_cylinder_read`, PR 10468) had the same defect, fixed there.

**The tie's plane is fixed on main** (`sides_parted`): how far one tied side lies past the other off the plane, and the depth their slopes leave, are one distance decided within ε. No body changed.

## Fix

Add the two distances and decide the sum within ε once, for the first two. Both are values already read, and the change only certifies less. For the collapsed side, prove the case of one heading if it is to be read apart.

For the third, find how far the dropped strip can carry a point across the separator. That bound decides what is owed.

Each wants a row that refuses 0.6 ε of each distance together and parts either alone, and a count of the bodies newly refused at three ε.
