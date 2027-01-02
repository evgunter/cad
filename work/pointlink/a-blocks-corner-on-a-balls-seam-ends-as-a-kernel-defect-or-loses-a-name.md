---
id: a-blocks-corner-on-a-balls-seam-ends-as-a-kernel-defect-or-loses-a-name
kind: issue
title: A block's corner on a ball, an edge tangent along the ball's seam, refuses as a kernel defect in all six operations, or builds and gets no name
status: open
opened: 2027-01-02
priority: P1
cost: M
---

A ball of radius 0.2 and a unit block whose corner stands on the middle of the
ball's seam, one edge of the block leaving tangent along the seam. Nothing touches
itself. The block is turned about that edge; the angle is the one from the block's
third edge to the ball's centre, away from its second. In the editor, on main at 481602745f7:

| Angle | `∪`, both orders | `∩`, both orders | block − ball | ball − block |
|---|---|---|---|---|
| 15° to 75°, 195° to 255° | named | named | named | named |
| 105° to 165° | **no name** | named | named | **no name** |
| 285° to 345° | **defect** | **defect** | **defect** | **defect** |
| 0°, 90°, 180°, 270° | typed limit | typed limit | typed limit | typed limit |

every 15°. What the user reads:

- *defect*: "the Boolean's result is not a finished body, so no body is returned: a
  solid's volume could not be computed to check that it is not inside-out: a sphere or
  spheroid face's boundary does not bound a region of its surface. There is no way
  through: this is a kernel defect or a damaged file";
- *no name*: "name emission failed: no naming rule covers this construction; …
  edge 2v3 does not lie between two faces as the result's incidence reads it, and a
  seam is named from two. There is no way through yet";
- *typed limit*: `CurvedPierceUnsupported`, "an edge … touches or crosses a face of the
  other operand away from that face's edges".

**It is the seam.** With the edge along a meridian 40° away, at 30°, 120°, 210°, 300°
and 330°, every operation is that typed limit. On the seam the ball has a vertex at the
point, so the pair is read there and the limit is not met.

## What is known of the cause

Neither refusal is traced. One thing is wrong beside them, by run: **the block's edge is
left without a class**. Of 1,134 operations that build over 300 such poses, 1,114 leave
the partner unread (`BooleanNaming::unread_partners`), the ones that the editor names
among them, so that alone does not make either refusal. No document met the refusal that
an unread partner has of its own (`PartnerUnread`).

The ball's vertex has two sectors, the halves of its one face beside the seam, in one
tangent plane. The edge is on that plane at first order, and its side of it is given by
its bend, the same to both. A parity arc starts only at a sector whose plane the cone's
own reading puts the edge off (`link::Cone::reads_with`), and neither half is that. So
the cone has no reference (`ReferenceInBand`), though both sides say where the edge is.

**A second pose with an unread partner**, which wants the same cure: a rod whose rim
leaves along a block's edge (family `rod`, seed 60), in all six operations. There the
two faces at the ray are not in one plane, and a crossing on it is unplaced.
`link::Cone::crossing_at_a_shared_ray` at 7b78d18494739d5a07419be9578222e452a75f78
(PR 11904, not landed) places it, and does nothing for the seam: something to start
from, or to throw away for one cure of both.

**To take it again**: the branch `probe/self-touching-faces`, `probe/self-touch/`:
`editor/seam_probe.rs`, and the families `plain` and `rod` of `bin/curved.rs`.

**Done when** the table has no defect and no missing name, and neither pose leaves a
partner unread.
