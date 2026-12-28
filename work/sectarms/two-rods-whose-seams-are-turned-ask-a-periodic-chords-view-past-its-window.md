---
id: two-rods-whose-seams-are-turned-ask-a-periodic-chords-view-past-its-window
kind: issue
title: Two rods crossed at an angle refuse at some turns of their seams: a periodic chord's view is asked past its window
status: open
opened: 2026-12-27
priority: P1
cost: E
refs: [main-red-the-tilted-rods-other-spins-row-asks-a-periodic-view-past-its-window]
---

The meet of two round rods refuses at 8 of 36 turns of their two seams, at
ε 1e-6, on main at c32c9cff814 merged into `lathe/boolean-elliptic-wall`
(`7e9e64552f7`):

> euler operation refused: edge 9v1's description does not certify: a periodic
> cubic has no clamped view over [-0.5530178098676721, 0.44698219013232793]: a
> view is a forward span inside [0, 2]

**The pose**: a rod of radius 1 about `z` and one of radius 0.4 about
`(0, sin 1.47, cos 1.47)`, moved 0.62 along `x`, so that it breaks out of the
wide one's flank, each 2.3 · 1.4 / sin 1.47 long, their seams turned by sixths of
a turn from 0.37 of one. With the wide rod leaned so that its section is an
ellipse of 1.5 to 1, one of the 36 refuses so.

**Why (read, not tried)**: the span is one period to the rounding, and an ulp more
as its ends are written. `PeriodicNurbs3::admits_view`
(`crates/geom/src/curves/periodic_nurbs.rs`) takes `b ≤ a + period`, and here
`a + 1` is 0.4469821901323279, one ulp under `b`. The start was made as `b − 1`,
the one way round that the test does not ask. `a ≥ b − period` beside the two it
has would admit all three spans seen (−0.6289762598788116 to 0.3710237401211885
and −0.5431702622084944 to 0.45682973779150565 are the others).

The row in `refs` is closed on the ground that this error cannot arise on such
spans.

Three more of the 36 refuse, on the round rods and on the leaned one alike, with a
loop inside both faces that no edge crosses: `germ/interior-loop-cut-in`.

## Done when

Two rods meet at all 36 turns but those three, as a row.
