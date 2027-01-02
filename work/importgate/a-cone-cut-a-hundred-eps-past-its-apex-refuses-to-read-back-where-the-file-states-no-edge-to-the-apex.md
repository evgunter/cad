---
id: a-cone-cut-a-hundred-eps-past-its-apex-refuses-to-read-back-where-the-file-states-no-edge-to-the-apex
kind: issue
title: A cone cut a hundred ε past its apex refuses to read back where the file states no edge to the apex
status: open
opened: 2027-01-02
priority: P4
cost: M
---


Found while closing
[`a-cone-face-cut-just-past-its-apex-with-a-hole-refuses-where-no-bound-is-stated-outer`](a-cone-face-cut-just-past-its-apex-with-a-hole-refuses-where-no-bound-is-stated-outer.md).

A cone of radius 1 and height 3, cut along its axis 1e-4 past its apex, with a
pocket in its wall, at `CAD_TOLERANCE_EPS=1e-6`. With the wall's edge to the
apex left out of its bound, the file refuses whichever way its bounds are
labelled, the right way too: the cut's edge "does not certify", "limb 3
(uniqueness tube) escalated: enclosure [-2.33, 1.27e-2]". As exported, with
that edge, it reads, and at 1e-9 and 1.37e-12 both read.

Not traced. The import adds the edge to the apex itself there
(`crates/step-import/src/normalize/singularity.rs`), which parts the cut's edge
close by the apex, and the part that it leaves is what refuses.
