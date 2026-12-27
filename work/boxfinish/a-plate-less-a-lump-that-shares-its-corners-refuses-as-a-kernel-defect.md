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

**Main does the same.** There the plate's own cut refuses `EdgeInFace` in its list's
order, and in half the turns of that list it builds the same plate, face for face.
In each of those main refuses these with the same words.

**Not traced.** Not known: whether the two have one cause, and the least document.

**Done when** the three build, with volumes that add up.
