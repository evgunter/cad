---
id: spiric-focal-and-projected-pcurve-rows-never-compare-equal-so-their-faces-never-carry
kind: issue
title: A face whose rows are spiric, focal or projected images never carries its embedding facts: PcurveCache::same_as answers false for those images
status: open
opened: 2026-12-06
priority: P2
cost: M
refs: [a-finish-carries-the-embedding-facts-of-unchanged-face-pairs]
---

## What

`crates/geom-brep/src/pcurve_cache.rs` `PcurveCache::same_as` reads a
spiric (`Pcurve::Spiric`), focal (`Pcurve::FocalSection`) or projected
(`Pcurve::Projected`) image as never equal to another, so
`crates/topo/src/carry.rs` `same_face` never matches a face with such a
row, and every pair with that face is asked again at every finish. The
tour's Klein loop and torus vessel carry such rows, so their chains
carry nothing at those faces.

## Done when

The three images compare by content (`Real::same_value` on every
scalar of `SpiricImage`, `FocalImage` and `ProjectedImage`), with a pin
that a Boolean leaving such a face untouched carries its pairs.

