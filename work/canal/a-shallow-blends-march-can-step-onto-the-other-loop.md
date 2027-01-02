---
id: a-shallow-blends-march-can-step-onto-the-other-loop
kind: issue
title: Along two nearly parallel cylinders the blend's spine is lost where its two loops come close
status: open
priority: P3
cost: E
opened: 2026-12-28
---


Cylinders of radius 10 mm and 9 mm whose axes cross at 1 degree, with a
0.5 mm fillet on the sides `Along, Against`, are refused at 1e-6 m and at
1e-9 m with `BlendFitError::SpineLost` at x = −10.5 mm. The spine that was
asked for lies wholly at x > 0. Two cylinders that cross have two spines,
and the march (`Guide::follow` in
`crates/geom-brep/src/blend_fit/spine.rs`) has stepped from one onto the
other, which it then cannot follow back to its start.

It is a false refusal and nothing worse: a stretch that is not the one
described does not certify. The angle is less than any part is likely to
have.

To answer: a step of the march that is known to stay on its branch, for
example by the contraction that the certificate's branch check already
uses.
