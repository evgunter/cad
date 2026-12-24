---
id: a-spline-body-against-its-copy-refuses-before-the-on-verdict
kind: issue
title: A body with spline faces, booleaned with an identical copy, refuses CurvedBooleanUnsupported or CurvedPairUnsupported before the On verdict
status: open
opened: 2026-10-29
priority: P2
cost: H
---


Found by the sweep on `splitdoor/curved-copy` (the class: a curved body against a coincident copy).

## What

Three spline bodies against identical copies refuse every op at ε = 1e-9, before the no-crossings path:

- `lofted_cylinder(1)`, `loft_prism`, `swept_elbow` (`sweep::test_support`): `∪` refuses `CurvedBooleanUnsupported { operand: B, face: FaceKey(3v1), kind: Nurbs }`, and `∩` and both differences `CurvedPairUnsupported { site: RevertRoster, operand: A, face: FaceKey(3v1), kind: Nurbs, other_face: FaceKey(1v1), other_kind: Plane }`.

The carrier ladder has no spline description (`boolean::carrier_pair::face_carrier` answers `None` for NURBS and `Approx`), so the glue door never settles a spline face with its copy, and the operand gate's pair-scoped curved arms refuse the spline pairs by kind.

Probe: `curved_copy_against_itself::curved_copy_sweep` (ignored), its three spline rows.

## Owed

A spline carrier the ladder can compare (`coincide/the-carrier-ladder-cannot-read-a-spline-carrier-so-coincident-spline-faces-never-merge`), then the same path the analytic copies take: the pair settled one carrier and held for the shells' `On` verdict. The pair-scoped gate would have to admit a settled spline pair. (The fallback's NURBS re-gate this sentence also named is retired, 2026-12-14, `sectarms/flush-regate`: a NURBS face's fallback pairs are the section pass's, which holds a settled pair for the shells' `On` verdict.)

## Merged from the-side-certificate-has-no-row-or-argument-on-a-spline-carrier (2026-12-24, band P3 → P2, its band)

The side answer for a deferred one-carrier pair (`ops::OnDeferred::hold`, `answered`) rests on the fallback having no null pair: the vertex classifier lumps each in-face vertex's on-sectors, so every way a shell leaves a shared patch lies to one side. That is argued and pinned on analytic carriers only. No spline pair is settled today, so none is deferred, and this row's refusal keeps the gap visible.

The change that admits a spline kind to the carrier ladder's inventory therefore also:
- pins a spline pose of each shape in `two_rims_review_probes` (two lengths, partial overlap, a step) against a membership oracle;
- checks that the vertex classifier mints a null pair, or refuses, at an in-face vertex of a spline wall whose sectors read two classes. The lumping needs a declared coplanarity and refuses on a curved pierced face whose carrier algebra needs an origin.
