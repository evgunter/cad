---
id: limb-3-does-not-read-its-tube-across-a-seam-beside-the-image
kind: issue
title: Limb 3 reads an edge's tube on a closed wall only on the lap its image is in: the part past a seam beside the edge is not read
status: open
opened: 2026-12-23
cost: M
priority: P2
---

Filed by the lane that built the seam crossing of a wall's image
(`a-wall-image-does-not-cross-a-closed-side-in-the-cover`).

## What

The tube proof reads a wall over its own knot rectangle
(`ssi::certify::probe_tube_chart`, `probe_tube_pair`). An image that
crosses a seam is cut there and each piece is laid in the rectangle
(`chart_cover::laps::between_seams`, read by `ssi::certify::one_rung`), so
each lap's part of the tube is proved to hold one arc.

Where the tube is wider than the edge's distance to a seam it does not
cross there, its boxes are cut at the rectangle's side, and the wall on
the other side of the seam, which the tube also holds, is not read. An
edge that ends on a seam, or runs beside one, has been read so since
before crossings were imaged. A crossing adds the two corners beside the
point where it crosses.

So the tube claims one arc on what it read, and a second branch that lies
within the tube but wholly past the seam is not seen. The certificate's
other limbs do not depend on it: the edge is on both surfaces within ε
either way. What could be missed is a neighbouring branch. No body is
known that shows it; none was searched for.

## Done when

The boxes past a closed channel's side are read on the rectangle's other
side, in the crossing's pieces and beside an edge that only runs near a
seam, or a tube that reaches past a seam is narrowed until it does not,
with a row whose second branch lies past the seam.
