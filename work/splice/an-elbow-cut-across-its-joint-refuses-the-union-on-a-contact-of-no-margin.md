---
id: an-elbow-cut-across-its-joint-refuses-the-union-on-a-contact-of-no-margin
kind: issue
title: An elbow notched across its pipe's joint refuses the union with the piece: whether a recorded contact holds along its witness has no margin
status: open
opened: 2026-12-26
priority: P0
cost: M
---

Found by the STEP round-trip survey (2026-12-26). Measured on main with PR
11639, which lets a pipe's joint be split.

## What

An elbow (a circle of radius 0.25 swept along a line of 1 and then round a ring
of radius 1 through 1 rad) is cut by a brick that takes one side of it (y > 0.1,
x > 0.1 or x < -0.1) over 0.8 < z < 1.2, across the joint of its cylinder and
its torus. Both parts build and are valid. **Their union refuses** at ε 1e-6,
1e-9 and 1.37e-12:

    Escalated { decision: Coincidence(Contact, Moot),
                predicate: ContactVerifyRead::SecondOrd…, margin: 0 }

A margin of zero is an exact tie that the reading takes for undecided. The
cylinder and the torus touch along the joint's circle, and their curvatures
along it differ in one direction only, so a second-order reading along the
circle itself is zero by construction. That is where I would look first; it is
not traced.

The brick that takes the elbow's whole width there refuses otherwise,
`CurvedPierceUnsupported`: an edge of one part touches or crosses a face of the
other.

A notch in the elbow away from the joint stops where a plain bar's does
(`a-round-bar-notched-part-way-does-not-unite-with-its-notch`), and one in a
bend alone at the spiric and spline edges that a plane cuts in a torus.

## Done when

The elbow unites with its piece in both orders at the three ε.
