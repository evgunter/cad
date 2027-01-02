---
id: a-slanted-section-refuses-between-its-joints-band-and-its-arcs-boxes
kind: issue
title: A slanted section 8 to 10 ε off a closed wall's seam refuses, though it leaves away from it
status: open
opened: 2026-12-30
priority: P2
cost: E
---


## What

A corner of a brick stands `d` off a closed spline wall's seam, and its face
cuts the wall on a slant and leaves away from the seam. The operation builds
where the corner is within 10 ε of the section's **joint** on the seam, and
where it is well off it. Between the two it refuses
`SectionSiteRead::SiteAtJoint`, though the corner lies on the one arc that
leaves away.

Measured on the straight closed wall, in PR 12285's review:

| tool | ε | builds at `d`/ε | refuses `SiteAtJoint` at `d`/ε |
|---|---|---|---|
| a vee with no top, its face sloped about 0.88 | 1e-6 | 3, 7, 10.5, 11 | 7.6, 8, 8.5, 9, 9.5, 10 |
| the same | 1e-9 | 7, 10.5 | 8, 9.5, 10 |
| the same | 1.37e-12 | 1.5 | 9 |
| a leaning floor, slope 0.5 | 1e-6 | 3, 7, 8, 8.5, 8.9, 10.5, 11 | 9, 9.3, 9.6, 10 |
| an upright end face leaning 0.3 off the seam (its joint 3.48 `d` away) | 1e-6 | 1.5, 11 | 3, 9 |

Asked of the section alone, at slope 3, germs that leave away from 11, 15 and
30 ε off the joint refuse as well.

It is no loss: main refused the same poses before the joint was listed
(b43df9b5f53, `GermSectionUnbuilt … PadsMeet`, at 3, 9 and 10 ε) and after it.

## Cause

The band is one round the joint, and on a slanted section the joint stands
further off the corner than the seam does.

- Within 10 ε of the joint the corner is *beside* it, and
  `CarriedSection::left` (`crates/geom-brep/src/pair_section.rs`) picks the arc
  by the germ's direction.
- Past 10 ε it is decided off the joint, and `site_or_beside` asks which arc's
  boxes hold it. The boxes are widened by 10 ε along each axis, and the two
  arcs' boxes meet at the joint, so both can still hold it. That branch refuses
  (`beside_joint`) and does not ask the germ's direction.

`a_leaning_pocket_is_told_from_the_seam_by_its_distance_from_the_joint`
(`crates/sweep/tests/a_closed_spline_wall_cut_across_its_seam.rs`) holds a pose
of each kind as they are, 8.5 and 9 ε.

## What would close it

A site that reads on both arcs of a joint and is decided off it is handed back
with the joint, as one beside it is, and the germ's direction picks the arc
there too. The refusal stays for a germ that leaves toward the joint and for a
reader that knows no direction.
