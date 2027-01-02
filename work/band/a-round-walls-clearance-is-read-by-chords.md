---
id: a-round-walls-clearance-is-read-by-chords
kind: issue
title: "blend: a fillet of two upright edges refuses well under the largest size where the wall between them is round"
status: open
opened: 2026-12-25
priority: P2
cost: M
refs: [a-corner-of-three-requested-edges-with-a-round-rim-builds-no-patch]
---

Rounding both upright edges of a half-disc plate, or every edge of it,
refuses `FaceClearanceUncertified` from a size at which the two bands still
stand well apart on the round wall. The refusal says that the setbacks are
more than the distance between the edges, and names the screen as
conservative, so a person is told to go smaller and not why.

Measured 2026-12-25 at ε 1e-9, radius 1, the two uprights alone (the same
sizes refuse with every edge asked for):

| plate | builds up to | the largest ball that fits |
|---|---|---|
| half disc | 0.464 | 0.5 |
| segment whose arc turns 240° | 0.633 | 0.75 |
| segment, 300° | 0.723 | 0.933 |
| segment, 340° | 0.747 | 0.992 |
| crescent (240° out, 120° in) | 0.365 | 0.5 |

`battery::face_clearance` takes both setbacks off one straight distance
between the two edges. On a round wall both setbacks are chords from an edge
to its ball's foot, and so is the distance. Chords do not add: two arcs of
60° have chords that sum to the chord of 180°. Past a half turn the distance
shrinks as the wall grows, so the longer the wall is, the sooner it refuses.

**What it takes.** Between two rulings of one cylinder, read the setbacks and
the room as arcs about its axis, where they add. The arc between the rulings
is the face's own, and which way round it runs is the face's to say. The
refusal's claim (`ClearanceClaim`) is in metres, and an arc length is one.
`band_round_patch::a_patch_builds_up_to_the_largest_size` pins today's
refusal at 0.49 on the half disc.
