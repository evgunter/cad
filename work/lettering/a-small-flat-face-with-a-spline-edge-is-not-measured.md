---
id: a-small-flat-face-with-a-spline-edge-is-not-measured
kind: issue
title: A small flat face with a spline edge is not measured, where the same face with straight edges is
status: open
opened: 2026-12-27
priority: P2
cost: E
---

A flat face whose edges are lines and circles is measured in closed form. One
with a spline edge goes to the quadrature, which also asks that the face's mean
width, its area over its perimeter, stand past the band
(`geom_brep`'s `props/quad/run.rs`, `face_extent`). A square's mean width is a
quarter of its side, so a square face of less than 40 ε is refused there and
measured in closed form.

**What it takes from a user.** A bar 30 µm square, swept along a screw at
ε = 1e-6, is measured. Cut by a plane square to its axis, the Boolean returns
its body and `mass_properties` refuses it: "whether the face's area is positive
is undecided", at 6.4e-6 in a band to 1e-5. So for sides of 36 µm and 44 µm;
100 µm is measured. The corner post that a hole leaves of a twisted bar does
the same: of 24 random bars bored at 1e-6, two, with posts 22 µm and 48 µm
thick. At ε = 1e-9 the faces are a thousand times smaller.

**The way through today** is a tighter tolerance, which the refusal names.

## Done when

The two lanes ask one question of a flat face's size, or a page says why they
do not, and a test holds a small face with a spline edge to the answer that
its straight-edged twin gets.
