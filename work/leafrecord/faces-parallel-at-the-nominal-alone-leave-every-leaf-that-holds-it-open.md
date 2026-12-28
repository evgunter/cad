---
id: faces-parallel-at-the-nominal-alone-leave-every-leaf-that-holds-it-open
kind: issue
title: Two faces parallel at the nominal alone leave every leaf that holds it open: a boolean asks whether they are parallel before it asks anything they need it for
status: parked
opened: 2026-12-24
priority: P1
blocked_on: [7948]
refs: [a-line-clear-of-a-plane-is-asked-whether-it-is-parallel-to-it, two-edges-parallel-at-the-nominal-alone-leave-the-leaf-open-in-the-census]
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

**Done** when 3 #222 certifies, and the six draws named below.

## Measured on main d626a2cfc5 (2026-12-24)

The draws read as they did: 1,355 succeed, 1,282 certify, and the same ten
stop here. Six more, refused later for another reason, open here first.

- **One asker leaves all sixteen open**, the glue door
  (`boolean::glue::decided_glue`), one pair a draw. It needs to know whether
  the two faces are on one plane, and goes on unglued where that is open. In
  every one the offset is definite over the whole box, 0.04 m to 8.7 m.
- **None of the ladder's readers needs "parallel".** All ask whether the two
  faces are on one plane, and an offset off zero says no.
- **Closing this question alone certifies none of the ten.** Each stops next
  at an edge against a plane
  (`a-line-clear-of-a-plane-is-asked-whether-it-is-parallel-to-it`).
- **With both closed, by prototypes, four certify**: 1 #251, 3 #184, 3 #222 and
  3 #228, and no draw is lost. The other six stop in the census
  (`two-edges-parallel-at-the-nominal-alone-leave-the-leaf-open-in-the-census`).
- **Those six are this row's now** (PR 11208, 2026-12-26): 1 #122, 1 #158, 1 #161,
  2 #123, 2 #165 and 4 #173. The census's question is cured, and each certifies
  once this one is closed, by the same prototype. Without it all six still stop
  here.

**Parked on PR 7948**, whose face-pair door replaces the ladder: a point known
past the band is asked first, and says two planes. By reading, that closes
this question. A second cure inside `plane_ladder` would be thrown away.

## A turned flush union meets it at most angles (2026-12-25)

Two flush blocks turned off the axes, a corner of the outer one sliding along its
edge so that one wall leans. Turned by an angle that the document holds, over
±1e-3 m on main `99853dd0702`, this question is the only reading left open:

| angle | corners that stop here |
|---|---|
| 0.1, 0.2, 0.3, 1.3 rad | none, they certify in one leaf |
| 0.45 rad | `(0, 0)` and `(0, 1)` |
| 0.7, 0.9, 1.1 rad | all four |

With a sine and cosine typed as numbers, 0.6 and 0.8, 0.5 and 0.5, and 0.625 and
0.75 each stop all four corners here. The document is in
`a-flush-union-turned-off-the-axes-certifies-over-no-box`. The same block with
its far side whole sliding leans no wall and does not meet it.
