---
id: a-plate-less-a-lump-that-shares-its-corners-refuses-as-a-kernel-defect
kind: issue
title: A plate less a lump whose cells stand on the plate's own cut refuses ResultInvalid, and the two united and met again JoinDesync, as kernel defects
status: open
opened: 2026-12-27
priority: P1
cost: M
---

**Found** in the comparison for the edge that follows a parted face
(`an-edge-in-a-face-is-parted-or-refused-by-the-order-of-the-joins-segments`), on
`ring_hunt corners 5056`, the generator on `boxfinish/ring-probe-face-names`,
`probe/ring-stack/`. `f64`, default ε.

**The document**, without its turn of 0.3 about `z`. Each is a prism along `z`; a side
with a bulge is marked after the corner that it leaves.

| | `z` | corners |
|---|---|---|
| lump, united in turn | 1 .. 2 | (0, 3), (0, 2), (1, 2.5) |
| | 1 .. 2 | (2.5, 1), (2, 0), (3, 0) -0.1 |
| | 1 .. 2 | (2, 2), (2, 1), (3, 1) -0.1, (3, 2) |
| | 1 .. 2 | (1.5, 1), (1, 0.5) -0.1, (1.5, 0), (2, 0.5) |
| | 1 .. 2 | (3, 2.5), (3.5, 2), (4, 2.5), (3.5, 3) -0.1 |
| | 1 .. 2 | (2, 1), (3, 1) 0.1, (3, 2), (2, 2) |
| | 1 .. 2 | (0, 2), (1, 1) -0.1, (1, 2) |
| plate | 0.5 .. 2 | (0, 0), (4, 0), (4, 4), (0, 4) |
| less | -1 .. 4 | (1, 1) -0.1, (1, 2), (0, 2) -0.1, (0, 1) 0.1 |

- **`plate ∖ lump`** refuses `ResultInvalid`, with one `RingMeetsOuter`: a ring of a
  face passes the outline's own point at another vertex.
- **`x = lump ∪ plate` builds**, and `x ∩ lump` refuses `JoinDesync`, "two live edges
  hold one edge's interior through the join's chords". `x ∖ lump` refuses as
  `plate ∖ lump` does. `lump ∩ x` builds.

**Main refuses the same operands in the same words, but behind another refusal.** On
main at 2679730657 the plate's own cut refuses first, `EdgeInFace`, in its list's
order, so the document stops there. In 5 of the 10 turns of that list tried it
builds the same plate, face for face, and then both refusals above come. So
nobody met these before that cut was cured. P1: ten prisms on one grid, and a part
of the operations builds.

**Perhaps kin:** `ring_hunt holes 5225`, both differences of its two plates, refuse
`ResultInvalid` with several `PinchCornerCrossed`. Main says so of `a ∖ b`, and stops
at `EdgeInFace` before it on `b ∖ a`.

**Not traced.** Not known: whether the two have one cause, and the least document.

**Done when** the three build, with volumes that add up.

## 2026-12-27 — the kin, traced by the review of PR 11874

`holes` 5225's `b ∖ a` is a wrong body, which the gate is right to refuse. Near
(2.25, 3) and (2.5, 2.75) the answer is three wedges that touch along lines, and the
result holds one vertex where two wedges need one each, so the cap's outline runs
from one wedge into the other across the empty side. It arises with one parting in
a face, and no order of the join's list avoids it. A smaller document refuses in the
same words on main in all 20 turns of its list:

- `a` = `[0.5,4.5]²` less the square `[2,2.5] × [2.5,3]`, and the diamond on the
  middles of that square's sides added;
- `b` = `[0,4] × [1,5]` less the triangle (1.5, 2), (2.5, 2.5), (2, 3).

The likely place, not confirmed, is `slit::part`, which joins an edge's two ends to
the vertices of the face's loops there, one vertex for both wedges.
