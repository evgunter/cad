---
id: a-round-body-leaned-by-less-than-the-band-refuses-to-re-import-as-ambiguous
kind: issue
title: A round body leaned so slightly that its wall is stored circular exports and refuses to re-import: its cap reads neither square to the axis nor off it
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Found by `lathe/oblique-arcs`, which let an arc extrude along any vector.

An extrusion leaned by so little that its rims rise by at most half of ε
stores its arcs' walls as circular cylinders, along the vector
(`Surface::swept_from_circle`, `crates/geom/src/surfaces/elliptic.rs`). The
body finishes and exports. On import the snap catalogue reads each cap
against the wall's axis (`SnapRelation::AxisNormal`,
`crates/step-import/src/snap.rs`), the tilt levered at the faces' reach,
which is longer than the rim is wide: past ε there and short of `10·ε`, it
refuses `Ambiguous { reading: SnapRelation }`.

Measured at ε 1e-6, 1e-9 and 1e-12 alike: an obround of radius 0.5 and a
height of 1 leaned by ε reads a gap of 2.5 ε and refuses; leaned by 0.3 ε it
imports, and leaned by 2 ε and more its walls are elliptic cylinders, which
the catalogue does not read, and it imports. The form turns on each arc's
own radius and the gap on the faces' reach, so a small bore in a long body
stays circular, and refuses, at a greater lean: a bore of radius 0.2 in the
same obround, 1.5 high, does at `3 ε` in plane.

The refusal is typed, and by the catalogue's own rule: a relation read in
the band is the file's ambiguity. What is odd is that the kernel's own
export states it.

## Done when

Such a body re-imports, or the catalogue's README rule says why a file the
kernel wrote may be ambiguous to it.
