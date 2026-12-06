---
id: the-rational-trimmed-arm-builds-its-area-blocks-before-its-flux-needs-them
kind: issue
title: The trimmed lane's rational arm builds its area blocks at face entry, so a MeasureCells refusal also refuses the flux
status: open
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
