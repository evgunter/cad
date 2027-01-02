---
id: a-faces-borders-follow-the-order-of-the-members-and-a-sketchs-first-corner
kind: issue
title: A flat face's Borders come and go with the members' order and with a sketch's first corner, though the names page promises that they do not
status: dispatched
opened: 2026-12-27
priority: P1
cost: M
branch: partorder/one-line-walls
---

**A promise that is not kept, and not only a name that is lost.**
`crates/editor-core/src/names/README.md` (N2) says of a boolean's faces:

> **What the name says is defined by the finished body and the members.** [...]
> what is read from one is the same whichever member came first. So every member
> order names alike, and an edit renames only the faces whose own holdings or
> walls changed.

Here the finished body is the same, and a face has `Fragment(Borders)` or lacks
it by the order that the members are written in, or by the corner that one
sketch starts from. So an edit that turns a sketch's list of corners renames a
face that it does not touch.

## The document

Three wedges along `x` about the line `y = 2, z = 1`, united in turn, then
intersected with a slab whose top is `z = 1`. Each profile is in `(y, z)`:

| | `x` | corners 0, 1, 2 |
|---|---|---|
| a | 1.5 .. 1.75 | (2.3233199880737665, 0.6766800119262334), (2.831212060905903, 1), (2, 1) |
| b | 1.125 .. 1.875 | (2, 1), (1.668120161950437, 1), (2, 0.6129334424994346) |
| c | 1.375 .. 2.25 | (2, 1), (2.37742522103206, 0.6225747789679398), (2.7851507483391247, 1) |
| slab | -1 .. 5 | (-1, -0.5), (5, -0.5), (5, 1), (-1, 1) |

The result has two faces at `z = 1`: b's, and that over a and c. Each holds area
of the slab's top, so each takes `Borders` over its walls. On main at
3dffda8e3f0:

- **The order**, every sketch from its corner 0: with the wedges in the order
  a, c, b or b, c, a or c, b, a both faces have `Borders`. In a, b, c and b, a, c
  and c, a, b neither has.
- **The corner**, in the order a, c, b: both have it with b's list from its
  corner 0, and neither has with b's list from its corner 2.

Over the 6 orders and the 27 choices of first corners, 66 of 162 lack it.

**PR 11263's branch names this document alike in all 162, and still has the
fault.** Its document is the same arrangement, two wedges on one side of the
line, the shorter within the longer's length, and one on the other side:

| | `x` | corners 0, 1, 2 |
|---|---|---|
| a | 1.375 .. 1.625 | (2.285315954938807, 1), (2, 1), (2, 0.5968973862694807) |
| b | 1.125 .. 2.5 | (2, 1), (1.3899446053236426, 1), (1.4014208509234571, 0.40142085092345725) |
| c | 1.25 .. 2.625 | (2.475351080029446, 1), (2, 1), (2.556408182193342, 0.4435918178066578) |

There 48 of 162 lack it, all with c united last (a, b, c and b, a, c). In the
order a, b, c with every list from its corner 0 neither face has it, and with
c's list from its corner 1 both have. On main 99 of these 162 lack it.

## How often

Of 2,100 drawn documents of this kind (five to seven wedges, then the slab), those
whose result has two faces or more at `z = 1`: 28 of 440 have a face that lacks
`Borders` on main, and 16 of 450 on PR 11263's branch. No face lacks it there and
has it on main. The first that the branch cures is `wedge/152`. Whether all the
rest should have it was not read: a face that meets no divider rightly has none.

## Where to look

Not traced. By reading: `Obstacles::plane_walls` (`names/borders.rs`) lets a lost
region border a face's edge only where the kernel's records say that the two run
along one line (`lines_of`, `shared`). Here every wedge has its edge on the one
line `y = 2, z = 1`, and which of those edges are recorded as joined or laid
along each other follows the fold's order. A line that no record links would
leave the region with one bordering face, which is no divider.

## Done when

Both documents name alike in all 162, with `Borders`, and until then the *Not
yet* list under that rule has a line for it, which it lacks:

> - where several members' edges run along one line on a plane: a face can lose
>   its walls by the members' order, or by the corner that a sketch starts from

Driver `names.rs`, its documents and the script `tab.py`:
`probe/ring-stack/` on `boxfinish/ring-probe-face-names`.
