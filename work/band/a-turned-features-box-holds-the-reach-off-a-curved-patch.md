---
id: a-turned-features-box-holds-the-reach-off-a-curved-patch
kind: issue
title: "The reach reads a face through its world box, so a feature clear of a blend can refuse: turned in space, or in place where a wall goes more than half round"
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
pose refused 240 of 2,600 whole feet, 340 of 2,592 whole mouths, 90 of 2,080
pockets' floors and 31 of 2,090 plates' tops. A square 2 across with a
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

## Read 2026-12-26 (nothing run)

What the code already has for either cure. `reach::metered` hands `face_bound`
an `extra` clearing read per cell (positive: the cell holds no point to meter).
`strip_face` fills it only with `off_replaced`, the regions other chains'
bands take, so nothing there tells a cell that the face's own trim misses it.
A read of the cell against the face's boundary would go in that hook with no
change to the walk.

A flat face of **another** solid piece already has such a read: `face_beside`
first asks `beside::no_deeper`, which cuts the face's own corners by the
reach's flat bounds, and falls to the cells only where that does not certify.
`strip_face`, for a face of the band's own piece, never calls it. It answers
"touches at most to the zero width", where this meter wants definitely clear,
it needs a straight outer cycle (its hull test, by the part read), and its
`by_edges` arm asks the other solid for a point, so it is a pattern to adapt
and not a call to add. It would cover the turned square holes' flat walls
here, and not round ones.

**A plain scene, on main by the review draws of PR 12249** (2026-12-29). A
block 13 by 11 with its top at height 1.5, a post 2 by 2 on it with a corner at
the outline's origin, and a second post 0.2 by 0.2 and 1.5 high beside its
front side, turned 30° in plan. The first post's foot, chamfered or filleted
at 0.4, with the second post 0.05 clear of the blend: it builds in place, and in
the turned pose above it refuses `FaceClearance`. At 0.1 clear it builds turned
too, and with the second post at 0° or 45° it builds at 0.01.

Of 21,723 scenes drawn for that PR (a hole or a second post beside a foot or a
mouth), 62 clear ones refuse so, all of them turned, and each builds with the
right volume in place. The feature's walls stand on the blend's own side in all
62: a post beside a boss's foot, or a hole beside a pocket's mouth. 11 of them
stand 0.13 to 0.46 clear.

**In place too, for a wall that goes more than half round** (2026-12-29). Scene
200023 of the `strip-ends` draws of PR 12249's review: a curved slot through a
plate, a post's sharp corner in its crook, the post's whole foot blended, 0.073
clear. The ring's reading holds the slot clear; the reach refuses its inner
wall, a cylinder, by -1.2e-8.

A plain ladder of it: a post over (2, 0) (0, 0.6) (0, -0.6) on a block, its
foot blended at 0.1 and at 0.2, fillet and chamfer, and a slot 0.1 wide bent
about (2, 0) with its middle toward +x, the inner arc of radius 0.75, 0.8, 0.9
and 1.2. The whole scene is turned in plan by the angle at the left, and the
slot goes round by the angle at the top:

| in plan | to 179° | 181° | 187° | 200° | 230° |
|---|---|---|---|---|---|
| 0° | all build | build | build | build | build |
| 20° | all build | build | build | build | 8 of 16 refuse |
| 33° | all build | 12 of 16 refuse | refuse | refuse | refuse |
| 45° | all build | build | build | build | refuse |
| 70° | all build | build | build | build | 8 of 16 refuse |

Turned in space, a bent slot has it at less than half round as well: of 181
answers read in the review of PR 12267, 61 (200 polygons, a slot of 5° to 355°
round a corner).

By reading: a wall that goes more than half round has a world box that can hold
part of the opening between its two ends. The cylinder runs on there and the
wall does not. The blend goes out through that opening, so a cell there lies on
the surface and in the blend, and no halving clears it. So a frame of the
face's own is not enough for this one: it needs the face's trim read, the
second of the two cures above.
