---
id: the-box-test-and-curved-faces-read-a-cells-carrier-where-its-faces-part-is-asked
kind: issue
title: The box test and curved faces still read a cell's carrier where the face's part is asked
status: open
opened: 2026-12-07
---


## Finding

E7's self-intersection scope (2) asks that non-touching cells **of M**
have images at positive distance, and a cell of M is a face's part of
a chart rectangle. PR 8707 reads that part on the distance path for
plane faces under the injectivity question only
(`crates/topo/src/clearance.rs:5129`, `parted_on_faces`, through
`LocalMemo::part` at `crates/topo/src/clearance.rs:2971`, which reads
no part off a plane at `:2984`). Two readings still take the cell's
whole carrier rectangle where the face's part is what is asked:

- **The box test**, `crates/topo/src/clearance.rs:2598`: `separation`
  of the two cells' carrier enclosures. The support test after it reads
  the parts, and no measured refusal needed the box, so this one is
  latent.
- **Curved faces' cells**: `Hull::of` (`crates/topo/src/clearance.rs:5238`)
  reads the carrier's net or mean-value form over the whole cell. A
  curved presentation's rectangle is not the hull of its corners'
  images, so `injective::plane_part_corners`
  (`crates/topo/src/injective.rs:3301`) does not extend as it stands.
  The merged-gate census's Plane/Cylinder and curved depth rows
  (`budget-refusals-on-valid-bodies-at-the-merged-gate`) are untraced,
  and a corner of a curved face near another face across crossing
  carriers would refuse at depth as the fin crown did.

The metric questions (`clearance ≥ c`, `min_separation`'s bracket) read
no parts either; their two sides may be in two frames, and a part is
read in its body's frame.
