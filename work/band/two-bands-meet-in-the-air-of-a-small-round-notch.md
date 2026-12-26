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
