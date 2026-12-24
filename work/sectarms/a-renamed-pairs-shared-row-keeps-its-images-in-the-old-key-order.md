---
id: a-renamed-pairs-shared-row-keeps-its-images-in-the-old-key-order
kind: issue
title: "`attach::rekeyed` renames an intersection's surfaces and clones its selector, so a shared row's two images trade surfaces where the renaming flips the key order"
status: open
opened: 2026-12-24
priority: P1
cost: E
---

Found by a designer of the fork on a spline wall cut in two, 2026-12-24,
in a throwaway prototype.

`rekeyed` (`crates/topo/src/attach.rs:2006`) maps both keys of an
`Intersection`'s pair and keeps `selector.clone()`. A `SharedRow` holds
its two images in the pair's key order, and `SurfacePair::new` sorts the
keys again. So where the new keys sort the other way round, each image
describes the other surface.

`CurveSelector::remapped_total` (`crates/geom-brep/src/description.rs:176`)
does the same renaming and swaps the images with the keys.

**Seen:** in the prototype the renamed edge refused as
`OneRecordUncertified` with `MapResidual`, and `remapped_total` in place of
the clone cleared it.

**Not shown:** that main can reach it. The merge re-describes an edge
through `rekeyed` where a class of faces takes one record, and a spline
wall's class is never made today. It will be once two spline walls can be
one surface.

## Done when

`rekeyed` renames through `remapped_total`, with a row whose renaming flips
the key order, and its other callers are looked at for the same clone.
