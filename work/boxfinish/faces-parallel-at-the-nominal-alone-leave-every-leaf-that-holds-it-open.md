---
id: faces-parallel-at-the-nominal-alone-leave-every-leaf-that-holds-it-open
kind: issue
title: Two faces parallel at the nominal alone leave every leaf that holds it open: a boolean asks whether they are parallel before it asks anything they need it for
status: dispatched
opened: 2026-12-24
priority: P1
branch: boxfinish/an-end-read-keeps-one-orders-record
---

Found by the certification draws (`probe/leaf-draws` on
`boxfinish/probe-section-line-leaf-draws` at 622e7de6d9, never merge): 1,600
random splits, unions and subtracts of prisms over a box, judged by the
drive's own rule. On main d87b462692, eps 1e-9, 1,355 succeed over the box
and 1,282 of those certify. This row is 10 of the other 73. A draw is named
`<seed> #<index>`.

**What happens.** `PlaneEqRead::Parallel` is open over the box and Zero at the
nominal. In all ten one corner of the first prism moves along x, which turns
one of its sides, and that side is parallel to a side of the other prism at
the nominal and at no other member: at the nominal the reading is under
2.5e-14, and at the box's ends 3e-6 to 1.4e-3, as large as the half-width.

**The box is right** to leave it open, and `f64`'s Zero is an accident of the
nominal. Dividing does not cure the leaf that holds the nominal until its
width is under the band.

**Pose, the narrowest box: 3 #222.** A subtract, the corner moving by
+-3.1e-6. The faces stand 0.157 m apart (`PlaneEqRead::Offset` at `f64`).

**Who meets it:** a wall whose angle is a parameter, drawn square to begin
with.

**What may cure it:** two faces that stand clear of each other all along
need no answer on whether they are parallel. In 3 #222 the offset alone tells
them apart.

The same shape at another question:
`work/boxfinish/a-centred-flush-unions-record-parts-on-whether-two-middles-are-one-point.md`.

**Done** when 3 #222 certifies.
