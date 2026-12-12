---
id: two-readers-decide-a-cell-holds-no-point-of-its-face
kind: issue
title: Two readers decide that a cell holds no point of its face, with no statement of which governs
status: open
opened: 2026-12-07
---


## Finding

The clearance walk now has two readers of "this cell holds no point of
its face", and they use different instruments and band rules:

- **`cell_region`'s `Outside`**, asked through `RegionMemo::ask`
  (`crates/topo/src/clearance.rs:3739`) and read at the walk's first
  step (`crates/topo/src/clearance.rs:2426`): the face's edges on their
  carriers in model space and its point door, a cell within `K · ε` of
  the boundary kept. Every question reads it, and its pair is
  discharged vacuously and counted in `CellReceipt::outside`.
- **`Presentation::Vacuous`**, read through
  `injective::plane_part_corners` (`crates/topo/src/injective.rs:3301`)
  as an empty part, which parts the pair in `parted_on_faces`
  (`crates/topo/src/clearance.rs:5129`): the face's chart lines,
  sheets and joints, with the presentation's ε concessions
  (`injective.rs`'s *The ε concessions*; the rule at
  `crates/topo/src/injective.rs:4517`). Only the injectivity question
  reads it, on plane faces, and only on a pair the support test left
  open. Its pair is counted as discharged, not as `outside`.

Nothing states which one governs where they disagree. A cell
`cell_region` keeps (within its band of the boundary) may read
`Vacuous` to the presentation, which then parts a pair the first
reader would have walked; the reverse cannot part anything, since an
`Outside` cell never reaches the second reader. Whether the second
reader's band is inside the first's (so the presentation decides only
cells the first declined), and whether the receipt should count those
discharges as `outside`, is not stated or tested.

## A third reader: a sphere cell's band off its poles (2026-12-12, `embedwalk/lune-pole`, PR 9028)

PR 9028 adds a third reader of "this cell holds no point of its face",
a twin of `cell_region`'s `Outside` on a narrower set:
`injective::sphere_pole_slivers`, read through `LocalMemo::poles` by
`clearance::cell_hulls`. On a sphere cell reaching a pole, it reads
the cell's band strictly between the polar slivers as holding no
point of the face. It needs two things: every chart box of the face's
boundary (each use's joint ends, and its row's pieces or latitude
line) is clear of every whole-turn copy of the band, with no slack;
and the band's station is placed `Out` by the face's point door
(`RegionMemo::station`, at the band). Its instruments are thus the
second reader's (the lift's rows and joints) plus the first's (the
point door), and its band rule is the door's, at the station only.

Like the second reader, only the injectivity question reads it, on a
pair the support test left open, and its pair is counted in
`CellReceipt::discharged`, not `outside`: a cell it reads as having no
band and no pole is `Part::Vacant`, and one holding a pole is parted
by `apart_by_support` over the pole's hull. The station it asks goes
through `RegionMemo::station`, so it lands in `RegionMemo::stations`
and counts in `BoundReport::decided()`, as the first reader's stations
do. The question this row asks, which reader governs where they
disagree, now has three readers to answer for.
