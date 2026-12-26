---
id: a-turned-seam-of-two-bands-near-tangent-is-refused-by-validate
kind: issue
title: "blend: a fillet round a nearly straight corner builds, and validate_geometric refuses the body where it is turned"
status: open
opened: 2026-12-26
priority: P1
cost: M
refs: [11084, 11184]
---

A flat face's rim turns by a small angle at a corner where one side is an arc,
the rim alone is filleted there, and the body stands turned in space. The
fillet hands a body back, and `validate_geometric` then refuses it: *an edge's
stored curve does not certify against its faces: its faces meet too nearly
tangentially to decide at this tolerance*. The same body in place is valid. A
person meets it at whatever reads the body next, and not at the fillet.

**The witnesses** (the review of PR 11184; main has the fault too). Outlines
as (x, y; bulge):

- the plate `(0.745119, -0.279685; 0.181496) (0, 0; 0.530816)
  (-0.248389, -0.369601; 0) (-1.6, -1.6; 0) (1.6, -1.6; 0)`, its top rim
  filleted at 0.06686. The least turn is 0.0031 rad;
- the foot of a boss over `(1.2, 0; 0) (0.017709, 0.751335; 1.663862)
  (0.159567, -0.491373; 0)`, filleted at 0.08622. The turns are 0.16 and 0.19
  rad.

The poses are those of `inv.py` and `rp.py` in
`analysis/review/round-corner-patch-all/` at `d5b4f4c4d54`.

**What is not known**: whether the check asks more in a turned pose than in
place, its read of the two bands' normals being wider there, or whether the
seam of the two bands (PR 11084) is stated more loosely than the check needs.
The fillet's own door for a nearly tangent seam
(`a-round-corners-fillet-refuses-where-its-bands-cross-at-a-small-angle`)
admits it.

**What would close it**: the two doors agree on such a seam in every pose:
the body is valid, or the fillet refuses.
