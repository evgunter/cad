---
id: an-edges-distance-to-a-face-is-asked-once-per-face-pair-holding-the-edge
kind: issue
title: An edge's distance to a face is asked once in each face pair that holds the edge
status: open
opened: 2026-12-20
priority: P4
cost: M
refs: [the-part-ask-costs-twenty-to-thirty-times-mains-walk-on-a-vertex-alone-pair-and-a-needle-tip]
---


Raised by a designer of the fork on `[ev]` PR 9619 (2026-12-20). It is cost only, with no soundness issue.

An unshared edge e of face X is also an edge of its other face W. Where both X and W meet a third face Z at e's end, the reading of e against Z (a part or a rest, `crates/topo/src/clearance/part_distance.rs`) runs once in the pair X/Z and once in W/Z. The distance is a fact of the edge and the face, not of the pair.

**Done when.** Each (edge, face) reading is taken once per verdict, or this is measured to cost too little to matter.
