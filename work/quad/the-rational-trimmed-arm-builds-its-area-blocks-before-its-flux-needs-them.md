---
id: the-rational-trimmed-arm-builds-its-area-blocks-before-its-flux-needs-them
kind: issue
title: The trimmed lane's rational arm builds its area blocks at face entry, so a MeasureCells refusal also refuses the flux
status: closed
closed: 2026-12-26
branch: quad/area-refines
opened: 2026-11-30
priority: P2
cost: E
---


Filed from PR 7881's review.

## What

`props::quad::trimmed` `Quotient::of` builds `QuotientBlocks`
(`MeasureCells::build`, `block_hulls`'s area reads) eagerly at face
entry. The blocks only serve the area's pads, but a `MeasureCells`
refusal (a degree past the quotient statement's ceiling, or a cut that
does not certify) refuses the whole face, flux included.

## Fix

Build the blocks where the area is taken, and let only the area refuse.
Or state that a face whose area cannot be read has no flux worth
reporting, since the extent gate reads the area. Then this is a
decision to write down, not a defect.

## The reason to write down is another one (2026-12-26)

No caller asks a trimmed face's extent gate now. The area is read by the
resolution question (a pad per measured area) and by the walk's climb, which
asks for an area at each round and refuses the face without one. So moving
the build changes no answer by itself: the face would refuse a step later.
Either a face's bounds say that the area was refused, and the caller that
asks an absolute question reads the flux alone, or the decision is written on
`Quotient::of`.
## Closed (2026-12-26, `quad/area-refines`)

By the second way, which is now written down (`first_area`,
`props/quad/trimmed.rs`): a volume is asked for to a displacement of the
boundary, which is a volume over an area, so a face with no readable area has
no answer to give, whatever its flux reads. The quotient statements are formed
where the area is read, one knot-span cell at a time and only the cells that
the face reaches (`crates/geom-brep/src/props/quad/area_blocks.rs`, `Density::statement`), so a cell off the face no
longer refuses it.
