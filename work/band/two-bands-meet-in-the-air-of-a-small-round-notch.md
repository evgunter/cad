---
id: two-bands-meet-in-the-air-of-a-small-round-notch
kind: issue
title: "blend: a face with a small round notch refuses its whole rim from half the size at which it closes"
status: open
opened: 2026-12-26
priority: P1
cost: M
refs: [a-rounded-rim-builds-over-a-hole-beside-a-turn]
---

The two sides beside a half-round notch each end at a sharp corner on its
mouth. Their bands do not meet in the solid, and the whole rim refuses at
about half the size at which the face closes: *the band of another chain of
the request cannot be certified clear*.

| outline (x, y; bulge) | closes at | main built to, before | builds to |
|---|---|---|---|
| (-0.7, -1; 0) (0.7, -1; 0) (0.12, 0.6; -1) (-0.12, 0.6; 0) | 0.233 | 0.149 | 0.122 |
| the same with the mouth 0.4 across | 0.357 | 0.238 | 0.197 |

Both verbs, as a plate and as a pocket's floor, on a ladder of steps of a
tenth. Found by the review of PR 11308.

**The cause**, by the review's model in the plane: beside a round rim the
other wall bounds a band only within `reach::walls_near`'s distance of the
vertex, which is the notch's width here. Past it the two sides' reaches run on
in the air of the notch and meet. Main bounded them by the notch's whole
circle, which let wrong bodies through elsewhere.

**What would close it**: the band beside a round rim bounded by the seam, as a
straight mitre's is by its plane; or a distance that is the crossing's own,
since past where the band's strip leaves the wall there is only air.

## Two shapes beside it, from the last review of PR 11308

- **Two blunt corners across a round short side, in the solid and not in the
  air of a notch.** Outline (x, y; bulge)
  `(-0.80063,1.229507;0.271946) (-1.122975,0.794739;-0.187475)
  (-1.100968,-0.093073;0.558595) (-0.163711,-0.900696;0.708385)`, chamfer:
  closes at 0.401, main before built at 0.379, builds up to 0.310 now. One
  random shape of 500. By the review's plane model it is `walls_near`'s
  distance again.
- **A corner clipped by a shallow arc and not by a line** stops at 0.4 to 0.6
  of the size that closes, before PR 11308 and after it alike.
  `(0,0;0) (1.6,0;0.1) (2,0.4;0) (2,2;0) (0,2;0)` builds to 0.369 of 0.615.
  The plane that bounds a mitre is for two straight bands.

## Read 2026-12-26 (nothing run)

`reach::walls_near` takes its distance as the least of three: the far end of
each of the two edges, and where the carriers cross again
(`Seam::crosses_again`). At the notch the arc's own far end is the other side
of its mouth, so the mouth's width caps it whatever the second crossing is.
One `r` then serves both walls (`Bound::SideNear`), so the long straight side's
wall is cut as short as the arc's. Its doc argues the distance for the two
edges together; whether each wall could carry its own is not argued there.
