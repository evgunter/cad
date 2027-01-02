---
id: a-cylinder-as-wide-as-a-threads-crest-refuses
kind: unit
title: A shank or a blank exactly as wide as the thread refuses
status: dispatched
opened: 2026-12-26
priority: P1
cost: H
---

A shank of the crest's own radius joined on the thread's end refuses
(`PairRefusalSite::ScrewStand`, `ScrewMeets::Along`), and so do a blank of that radius less a die
and a bore of the root's. It is the ordinary bolt, drawn by its nominal size.
The way through that the refusal names works, and was run on M6 x 1: a shank
2 um wider or thinner than the crest joins, and a blank as much wider cuts.
At 0.02 um the wider ones still do, and some of the thinner ones are refused
as undecided.

A rounded crest or root refuses the same way at its widest or narrowest, where
the cylinder touches it along the whole helix. A little off that the two
surfaces meet at a small angle, and where a point of the section stands is
undecided (`SectionSiteRead::SiteFootAlong`): on a coil of round wire of
0.5 mm radius about 5 mm, from 0 to about 0.03 mm inside its widest. That is
why the refusal says a hundredth of the radius, which works there and on M6.

`geom_brep::screw_stand` answers `Along` for such a cylinder: the section
stays at its radius for a stretch, so there is no column to cut in. The gate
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
the fit has the same trouble. Two ways on:

1. read a screw wall's normal and bend from its screw and its section, and
   not from the fit (`FaceJet`). It holds for every wall of a screw;
2. mint a crest whose section is parallel to the axis as a true
   `Surface::Cylinder` in the sweep. Coincident cylinders are already joined
   without being declared, but the helix edge that leaves along such a wall
   reads its bend in the band.

A blank less a die of the same radius also needs the carrier ladder
(`carrier_pair`) to read the crest as a cylinder, which the second way gives
for nothing.

`pncad::thread` with a clearance of zero on a bar of the size's diameter is
this cut, and is refused at 1e-9 and at 1e-6 on an M6 and an M8. At 1e-6 a
clearance of 0.01 or 0.02 mm is undecided (`ScrewStand`), and 0.03, 0.04, 0.1
and 0.15 mm are built. `docs/GUIDE.md` 3.4 tells a person to write a
clearance, and that sentence goes when this cut is made.

## Done when

A shank and a blank of the crest's own radius join and cut at 20 turns, both
hands, with the volume that the closed form gives.

**Review: dual, letter H.**
