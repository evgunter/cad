---
id: a-cylinder-that-grazes-a-section-is-undecided
kind: issue
title: A cylinder within some micrometres of a corner of the section, or that grazes a round wire, is refused as undecided
status: dispatched
opened: 2026-12-27
priority: P1
cost: M
branch: finethread/bend-at-a-point
---

Random cuts by a cylinder about the axis, at ε 1e-9, either operand first, in
upright and leaning stances, the tool through, flush, stopping inside or wholly
inside:

- **a thread of the M6 section, of one start and of several**: 96 operations
  of 24 poses, the radius from 2 % to 98 % of the way from root to crest, and
  none was refused;
- **round-wire coils**: 60 operations of 15 poses, and 20 refused, all as
  `BooleanDecision::PierceCurvature` ("whether an edge leaves a curved face
  steeply enough against its bend"): each at a radius 1 % to 2 % of the wire's
  height from its nearest or farthest, or within 0.2 % of its middle, where
  the flank is square to the cylinder
  (`a-rim-that-meets-a-cylinder-nearly-square-refuses`);
- **bars that are twisted**: 65 operations, and 4 refused, each a cut that
  leaves a hole in a wall
  (`a-cut-that-leaves-a-hole-in-a-wall-is-not-measured`);
- **sections drawn at random, two radii in five put 0.1 µm or 2 µm off a
  corner of the section**: of 264 poses 27 were refused in one order or more.
  Nine are holed walls. Nearly all the rest are such radii, and stand on a margin
  in the band: how a face stands to the wall (`BooleanDecision::ScrewStand`), whether a
  point lies inside a face, or how two corners overlap.

None of these is a wrong body. The way through is a radius a hundredth of itself
off the corner, or a tighter tolerance; for a wire, a radius off its middle by a
few micrometres and off its widest by a few hundredths of the wire.

The first two are one shape: a rim or an end edge that leaves the cylinder at
a small angle and with a bend, where the bend is bounded over a stretch and
charged whole. The screw and its section state both at the point
(`a-thread-is-seldom-cut-at-a-loose-tolerance` has the same cause, at a coarser
ratio).

## Done when

A coil of round wire is bored at 2 % and at 50 % of its height, or the refusal
names the radius that would do.
