---
id: the-census-cannot-pose-two-tiny-rims-of-an-imported-cone-band
kind: issue
title: twelve edges of an imported part with cut-off drill tips refuse at the at-rest census (curve_pair_pose_basin)
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Found by `importgate/curved-rings` (2026-12-23), once a curved face may hold
rings and a cone may state a band with no seam.

`usnistgov/engineering-design-models` @ `dc4ed1c352bf`,
`models/STEP/STI/clevis21/clevis21.stp` (ST-ACIS; US-Gov PD as asserted by
NIST; sha256 `4fff420338c4`) builds, and the assembled body's at-rest gate
refuses it with twelve `CensusUnsupported { cause:
Meeting(MeetUnread(Unsettled(Meter { row: "curve_pair_pose_basin" }))) }`,
one per edge. The file has six drilled holes, each ending in a cone whose
tip is cut flat at a radius of 1 µm (`CONICAL_SURFACE` of 3.937e-5 in), so
two edges for each tip; that the refused edges are the tips' own is inferred
from the count and not read. Open CASCADE reads the file as one solid of 48
faces and 1712743.5687 mm³.

A frustum the kernel revolves itself, its flat from 1e-2 m down to 3e-7 m
across, passes the same gate at ε 1e-9, so the size alone is not it. The
imported tip differs in its seam and in how its circles are posed; which of
them matters is not measured.

## Done when

The file imports at Open CASCADE's volume, or the refusal names what the two
edges are and what about them is undecided.
