---
id: a-round-body-leaned-by-less-than-the-band-refuses-to-re-import-as-ambiguous
kind: issue
title: A round body leaned so slightly that its file states a circular wall exports and refuses to re-import: its cap reads neither square to the axis nor off it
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

Measured on an obround of radius 0.5, 1 and 1.5 high, leaned by `k·ε` of its
height:

| `k` | ε 1e-6 | ε 1e-9 and 1.37e-12 |
|---|---|---|
| 0 to 0.3 | imports, circular | imports, circular |
| 0.5 to 1 | refuses | refuses |
| 1.5 to 3 | imports, elliptic | **refuses** |
| 4 and more | imports, elliptic | imports, circular until its semi-axes are two numbers |

The third row is the exported section's rounding. The kernel's own wall is
elliptic there, with semi-axes `r` and `r·cos θ` that are one number, so the
file states a circle and import reads a circular cylinder
(`FileBand::swept_wall`, `crates/step-import/src/interpret.rs`), whose cap
the catalogue then reads. At 1e-6 the two are apart by some `1e-12`, and it
reads an elliptic wall, which the catalogue does not. The form turns on each
arc's own radius and the gap on the faces' reach, so a small bore in a long
body refuses at a greater lean: a bore of radius 0.2 in the same obround, 1.5
high, does at `3 ε` in plane at 1e-6.

A wider probe, seven profiles that hold arcs, 1 high, leaned three ways to
either side by 0.3, 1, 2, 5 and 20 ε. At ε 1e-9 and 1.37e-12 all seven refuse
at ε and at 2 ε, the three of least reach (a disc of two arcs, a full turn, an
arc past a half turn) at 5 ε too, and the three of greatest at 0.3 ε: 120 of
644 bodies in all. At 1e-6 four profiles do, each at one of 0.3 ε and ε: 24.

**The window reaches a little past the band.** PR 10812's short check asked
about 3 000 bodies at each ε, of twelve shapes, leaned from 0.1 to 3e4 ε. Read
by the file's equal semi-axes, 9 of them at 1e-9 and 11 at 1.37e-12 refuse at
a rise past 10 ε and import where one semi-axis is moved by one unit in the
last place. All but one are a bored rounded rectangle (corners of radius 1 and
0.05) whose large arcs rise by 11.5 to 18.5 ε: not ambiguous there, but
`TierInvalid` on `CensusUnsupported`, "the meeting reading of two edges did not
settle". The other is an arc of radius 144 m that rises by 68 ε at 1.37e-12
(`Adoption`). So "4 and more" in the table holds of the obround and not of
every shape. At 1e-6 the ambiguity reaches further than the table says for
arcs of radius 89 m and more. No import answered wrongly, and every upright
body imports.

The refusal is typed, and by the catalogue's own rule: a relation read in
the band is the file's ambiguity. What is odd is that the kernel's own
export states it.

## Done when

Such a body re-imports, or the catalogue's README rule says why a file the
kernel wrote may be ambiguous to it.
