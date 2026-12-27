---
id: a-wall-with-light-corner-controls-past-the-band-counts-two-components-at-its-corners
kind: issue
title: a wall whose light corner controls stand past the band is counted as two components at its corners, and nothing is said of the wall between them, which lies in the band
status: open
priority: P2
cost: M
opened: 2026-12-24
---

Found by PR 10279's review, and main's too: a 10 by 10 wall in the band of a
plane whose light corner control points stand at 12 ε answers `Counted`, with
two components at the corners, and says nothing of the wall between them. The
review gave no more of the pose than that, and it has not been run again here.

## Why it may get through

The light controls lift the net past the band, so the net's hull does not read
the wall coincident, and nothing asks the wall itself. PR 10279 (closed, not
merged; branch `sectarms/rim-row-distance`) asks whether some point of the
wall leaves the band (`sides::leaves_the_band` there), but only where all four
sides lie in it along their whole length, and a side raised at a corner need
not.

## Next

Make it a row first. If the wall's cells read in the band away from the
corners, the section owes a refusal there, as it does for a wall in the band
everywhere.
