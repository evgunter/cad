---
id: a-spline-seams-slope-says-where-round-the-axis-it-leaves-an-apex
kind: issue
title: Where round its cone's axis a spline edge leaves the apex is read off its slope, which nothing certifies
status: open
opened: 2026-12-29
priority: P2
cost: M
refs: [the-booleans-readers-of-a-cones-apex-take-its-half-from-an-edges-slope]
---

## Finding

At a cone's apex a sector's bound is known by where round the axis it leaves
(`ConeApex::ruling_at`, `azimuth_from`, `turn` in `crates/topo/src/sector_face.rs`). For
an edge on a spline that is read off its slope, which nothing certifies. The half of
the cone no longer is (PR 12099), and this is what is left of the same reading.

**The error is not small on a narrow cone.** On one of half-angle 0.1 rad, a seam that
leans 0.25 rad sideways has its slope 68° round from its ruling, and one that leans
inward past the axis has it on the opposite side. Exactly along the axis, or over an
enclosure that holds it, the azimuth is undecided and refuses. A rounding off the axis,
at `f64`, it is decided by the rounding.

**No wrong answer is known.** Against the straight seam (volume, faces, edge classes),
45 or 60 bodies in three operations for each seam, at ε 1e-9:

| Half-angle | Seams | Alike | Differ | Refuse where the straight one answers | Both refuse | Answer where the straight one refuses |
|---|---|---|---|---|---|---|
| 0.1 rad | 9 | 1,554 | 0 | 786 | 201 | 24 |
| 0.5 rad | 3 | 654 | 0 | 300 | 126 | 0 |
| 1.4 rad | 3 | 396 | 0 | 594 | 90 | 0 |

Main gives the same counts for every seam that both were asked but the wide cone's that
leans to its other half, which is PR 12099's. The answers with no straight one to hold
them to have volumes that sum, and what the cone and the body share agrees with 40
million points drawn at random, to 0.3 %. The straight seam's refusal there is its
result's volume.


These are counts, and no argument.

**What stands in the way today.** Seams that lean past the axis, by 0.01, 0.03, 0.08 and
0.15 rad, are no bodies, on main and on PR 12099: the stored image refuses, `NoGeneralLane` on the azimuth
(`crates/geom-brep/src/pcurve_cache/projected.rs`). That was seen on these four, and it
is not known to refuse every one. **Whoever lifts or widens that refusal has this row to
answer first.**

## The cure

**Read the side off the edge's stored image, a certified distance out**, as the half is
read off the corners. An edge of a cone face has a chart image, whose azimuth is
certified against the edge everywhere but at the apex: within ε in space, so within
about `ε/r` at a distance `r` off the axis. At the apex end itself the image takes the
slope's azimuth and says so (`pcurve_cache/projected.rs`, "An end on the apex"). What is
missing is the reader that picks the distance and carries the error. PR 11070's
`along_faces` (`census/ground.rs`), which finds a stretch of a spline that tells which
way it runs, with an error, is the place to start once it is in. It is silent at an
apex now.

Refusing instead, where the slope's part across the axis is within the slope's own
error, is not open: main has no error for a spline's slope.

## What would raise it

P1 the moment a body answers wrongly for it.
