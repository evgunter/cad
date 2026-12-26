---
id: a-turned-features-box-holds-the-reach-off-a-curved-patch
kind: issue
title: The reach reads a turned face through its world box, so a feature clear of a curved patch certifies only from far clearer
status: open
opened: 2026-11-17
priority: P1
cost: M
refs: [7078]
---

Found by PR 7078 (lane `band-reach`). The reach's cell walk tiles each face's world box (`reach::face_bound`). A turned face's box reaches past the face itself. Against a curved region's bound, the cells near the box's corners cannot clear, and the face refuses `FaceClearance { bounded: true }` well short of its real clearance.

**Measurement.** The flush mixed corner's reflex void, a cube of side 0.04 near the fillet's torus patch (r = 0.1), turned 0.7 rad about `x` (`common::poses::torax_pose`):
- 3% of the size clear (0.003): refuses, margin −1.6e-3;
- 0.01 clear: refuses, margin −5.5e-4;
- 0.02 clear: builds.

In place, it builds 100ε clear. The chamfer's planar region builds at 3% turned. `band_mixed_corner_reach::a_turned_and_moved_mixed_corner_reads_as_it_does_in_place` pins the 3% case as "builds or refuses as a bound" and the 20% case as builds.

What a fix needs: cells read in the face's own frame (its plane's chart, a turned box), or the face's surface-distance clearing read over the trim rather than the box. The meter's "a clear face can be refused uncertified, never the reverse" holds either way.

**How common it is** (2026-12-26, `band/round-rim-corner-carve`). Of 9,184
bits 0.002 across, set by random blends in turned poses mostly near the edge
of what goes, main refused 151 that stood 0.0025 or more clear, about 1 in 45
of what was clear, by up to a quarter of the size. All that were read were
long blind holes and refused as a bound. In the same scenes with upright edges
asked for too it was 74 of 994. P1, since a hole beside a fillet is ordinary.

**A whole foot is lost to it in one pose.** A boss 4 high over the outline (0,
0; 0) (1.7, 0; 0) (2, 0.15; 0) (2, 2; 0.35) (0.2, 2; 0) (0, 1.6; 0), its foot
blended at 0.18 to 0.24, builds upright, and turned refuses at a wall that the
band does not reach, as a bound. Main built it turned. It is one pose of
seven tried (the review built it upright and in five others): the outline's
plane through (0.3, -0.2, 0.7) with the normal n = (0.3, -0.5, 0.8), its x
along n × (0.2, 1, 0.1) and its y along n × x, the block 3 deep and 13 wide.

**Mouths have it more than feet.** Over a ladder of 45 sizes on drawn
outlines (2026-12-26), of the requests that build in place, that same turned
pose refused 34 of 1,130 whole feet and 106 of 1,202 whole mouths, against 1
in about 900 plates' tops and pockets' floors. A square 2 across with a
corner clipped by 0.2, as a pocket's mouth: chamfered it builds in place at
every size to 1.33 and turned stops at 0.51; filleted it stops at 0.91. These
were sorted by building in place and not turned, and not each read.

**Upright poses have it for wide holes turned in plan.** The outline (x, y;
bulge) `(0, 0; 0) (1, 0; 1.58149) (-0.632342, -0.774689; 0)`, its top filleted
at 0.26531, with a blind hole 0.109 across at (-0.2719, 0.1137) whose sides
stand at 30° or 50° and whose top is 0.011 under the face: 0.02 to 0.04 clear,
and refused. With its sides along the axes it builds. Main built the turned
ones before `a-rounded-rim-builds-over-a-hole-beside-a-turn`, whose cut kept
the reach from being read there.
