---
id: a-cylinder-as-wide-as-a-threads-crest-refuses
kind: unit
title: A blank exactly as wide as the thread refuses, and so does a shank where the crest is rounded
status: open
opened: 2026-12-26
priority: P1
cost: H
---

A blank of the crest's own radius less a die refuses, and so do a bore of the
root's and any cylinder as wide as a rounded crest or root. A shank of the
crest's radius that only stands on the thread's end joins, where the section
runs along the axis there, since such a crest is a true cylinder
(`work/newverbs/a-side-along-the-axis-draws-a-cylinder.md`); and what such a
crest still refuses, a cylinder of its radius that reaches along it, is
`work/newverbs/a-shank-as-wide-as-the-crest-overlaps-the-thread.md`.

The way through that the refusal names works, and was run on M6 x 1: a blank
2 um wider than the crest cuts, and a shank 2 um wider or thinner joins.
At 0.02 um the wider ones still do, and some of the thinner ones are refused
as undecided.

A rounded crest or root refuses the same way at its widest or narrowest, where
the cylinder touches it along the whole helix. A little off that the two
surfaces meet at a small angle, and where a point of the section stands is
undecided (`SectionSiteRead::SiteFootAlong`): on a coil of round wire of
0.5 mm radius about 5 mm, from 0 to about 0.03 mm inside its widest. That is
why the refusal says a hundredth of the radius, which works there and on M6.

For a crest that is a fit, `geom_brep::screw_stand` answers `Along` for such a
cylinder: the section stays at its radius for a stretch, so there is no column to cut in. The gate
(`boolean::reduce::first_unsupported_pair`) refuses it where the two touch at
an end too, since the shank's rim then runs along the crest's end arc and the
two walls meet smoothly there.

A radius at any other corner of the section, a bend halfway up a flank, is
refused by name too (`ScrewMeets::Corner`): there the edge that two walls share
lies along the cylinder, and each wall's column is an end of its chart. A
radius a micrometre off cuts, and a shank of the corner's own radius that only
stands on the thread's end is joined.

**What a try at it found.** The commit `dd05076dbfb`, whose parent chain is
this branch's and which the next commit takes back, builds the joined shank.
It needed these, and each is worth keeping:

- a spline that lies on a cylinder is posed as lying on it
  (`pose.rs` `spline_composite`), and one that lies in a rim's plane as well
  is that rim's circle, wherever an edge is matched to a rim;
- a chord along a rim takes the partner's circle and not the fit's edge.

What stopped it is the finish: at the crest's end edge the dihedral between
the fitted crest and the shank's cylinder reads as a sliver
(`SliverDihedral`, margin 1.1e-9), because a normal off the fit's
derivatives is about 4e-7 rad off the screw's. The second-order reading off
the fit has the same trouble. The way on for a rounded crest is to read a
screw wall's normal and bend from its screw and its section, and not from the
fit (`FaceJet`). It holds for every wall of a screw. A crest whose section is
parallel to the axis needs none of it, being a cylinder.

## Done when

A shank as wide as a rounded crest joins on the thread's end and a blank as
wide cuts, at 20 turns, both hands, with the volume that the closed form gives.

**Review: dual, letter H.**
