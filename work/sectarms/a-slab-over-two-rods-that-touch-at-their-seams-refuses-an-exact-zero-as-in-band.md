---
id: a-slab-over-two-rods-that-touch-at-their-seams-refuses-an-exact-zero-as-in-band
kind: issue
title: Two rods that touch at a rim vertex refuse the slab across them as in band, on a margin of exactly 0, where the other fold orders build
status: open
opened: 2026-12-28
priority: P2
---

Found by the lane on `main-red-a-slab-union-builds-a-face-whose-ring-touches-its-outer-loop`, at ε 1e-9.

## What

Two rods of radius 0.5 about `(−0.5, 0)` and `(0.5, 0)`, `z −0.5..1.5`, each
of two half circles with a rim vertex on the x axis, so on the line where
they touch. The slab `x −2..2, y −1.5..1.5, z 0.3..0.6` goes across them.

- **(rod + rod) + slab refuses**, in both operand orders:
  `Escalated { decision: Coincidence(Sectors, Moot), margin: 0.0 }`. The
  margin is exactly 0 and it is refused for passing where a nonzero one is
  asked (`Rejection { sign: Zero, passes: NonZero }`). With one rod's seams
  alone on the line it is −1.8e-17 and refuses alike.
- **The other two fold orders build** the right volume, 18 faces.
- **With both rods' seams turned off the line** all three orders build.

A rod in a square tube refuses the same way with its seams at the touch
(−1.8e-17, both operand orders of the slab last), and builds in every order
with them turned by 0.3, 0.7 or 1.2.

What the two bodies that build then meet at tier 3′
(`BoundaryCrossesItselfUndecided`) is
`work/censusread/two-walls-that-touch-along-a-line-from-their-corners-are-unread-at-a-self-touch.md`.

Where a rod's profile starts is no choice that a user makes on purpose. Not
traced to the reading that asks.

## Done when

The refused order builds what the other two do.
