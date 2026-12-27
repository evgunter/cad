---
id: an-axial-offsets-rim-end-is-open-past-a-box-of-a-tenth-of-a-millimetre
kind: issue
title: A round shell's offset leaves its rim's end undecided over a box of a tenth of a millimetre, by an angle that is zero for every member
status: open
opened: 2026-12-27
priority: P1
cost: M
---


A round bar of radius 0.5 whose radius or wall moves by ±1e-3, shelled: no leaf
of sixteen certifies, and each is open at `OffsetAxialRead::EdgeAgreement`
(`crates/topo/src/offset_axial.rs`, `param_on`), before the cavity gate is
asked. On the leaf of ±6e-5 about the nominal the gap is [0, 8.8e-8], and at the
box's end, 1e-4 wide, [0, 5.6e-8], against a band of 1e-9 to 1e-8. At ±1e-5 two
leaves certify, and at ±1e-7 one.

`param_on` moves a circle's parameter by the angle between two rays from its
centre, `atan2((a × b) · n, a · b)`. The old point and the new stand on one ray
at every member, so the angle is zero and the gap with it. The enclosure of the
angle is as wide as the radius's own, and the gap reads it. Not traced: whether
the cross product is zero as an expression and is lost in the `atan2`, or before.

**It goes by the square of the leaf**, about 30 w² for a radius of 0.5 ± w: a rod
shelled in one leaf at `Sym<Interval>` passes at ±1e-6, and at ±1e-5 the gap is
[0, 3.4e-9]. So a box of ±1e-3 wants some two hundred leaves. Run on PR 11896's
head (`6bc54f6bbd0`), whose one form for the angle of two directions does not
close it.

A rod whose outline is two bulge arcs, and not a circle, refuses sooner: its
extrude leaves `CertifyRead::EndpointStart` open from ±1e-4, by about 4.5 w².
