---
id: a-box-of-a-corner-moved-within-the-band-closes-where-a-member-refuses
kind: issue
title: A box that moves a corner by less than the band closes, and a member of it refuses or records other verdicts
status: open
opened: 2026-12-27
priority: P1
cost: M
---

Found by a review of PR 11877. The pose is the least document of
[the self-touching face](a-boolean-at-a-point-where-a-face-touches-itself-refuses-most-operations.md),
with `a`'s box reaching y = 1.625: `b` is the box x 0.75–1, y 1.25–1.5,
z 0.75–1, and its corner at the point moves by the box, in quarters of a metre,
at ε 1e-9. All six operations close, with nothing open on the record. Of the
members drawn, these disagree:

| `b`'s wall moves | by | What a member does |
|---|---|---|
| along y | ±3e-10, ±2.5e-9 | the same bodies, but the verdicts part, first at `LinkRead::Plane` (Positive over the box, Zero at the member) or `LinkRead::Wedge` (Positive, Negative) |
| along z | ±3e-10 | some members the same; others refuse `LineMaterialUnread` in all six, where the box builds five and says `LineWedges` once |
| along both | ±3e-10 | as along y |

A certificate over such a box says of a member what a build at that member does
not say. The box is all within the band, so each refusal is one of a reading in
band. What the box asked at the first parting, and why it was not left open, is
not traced.

- Main has it too, with as many partings. PR 11877 makes it matter more:
  `b ∪ a` and `a ∩ b` build there now, where main refused.
- [The boxed wedge](a-boxed-wedge-drops-its-plane-where-a-point-may-stand-over-it.md)
  does not cure it: these are measured on a tree that has it.

**To take it again**: `boxes 0,1,2` on the branch `probe/self-touching-faces`
(`probe/self-touch/README.md`).

**Done when** no member of these boxes parts from its box, or the box stays
open.
