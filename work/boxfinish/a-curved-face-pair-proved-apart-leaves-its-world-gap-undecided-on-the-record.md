---
id: a-curved-face-pair-proved-apart-leaves-its-world-gap-undecided-on-the-record
kind: issue
title: A curved face pair that the backstop proves apart leaves its gap along the world's axes undecided on the record
status: closed
opened: 2026-12-25
priority: P2
cost: E
closed: 2026-12-25
branch: boxfinish/a-curved-pair-proved-apart-leaves-nothing
pr: 11233
---


Found by the document of
`a-face-pair-that-stands-apart-leaves-its-planes-undecided-tilt-on-the-record`,
once its planes left the record. The fault is the same, at a third reader.

Arm 1 of `sweep_cross_solid_backstop` (`crates/topo/src/census.rs`) reads a
face pair's gap along the three world axes first (`CensusRead::BackstopGap`),
and then the pair's own separation reading (`face_pair::faces_parted`). Where
an axis's gap is in the band and the second proves the pair apart, the
candidate is clear, but the first reading's escalation is on the log, and
`k_stats::read_candidate` keeps a clear candidate whose log holds one. The
drive then refuses the leaf as final.

**The pose**, eps 1e-9: a cube with a corner cut off across its top, from
(1, 0) to (0, 1), its top at `1 + h`, and a cylinder of radius 0.12 about
(0.85, 0.85), standing on `z = 1`. The two are about 0.3 apart at every
member. They are assembled, and a union takes the assembly. The drive goes to
depth 8, with either solid first:

| `h`, in eps | certified | refused |
|---|---|---|
| -60 to 60 | 0.844 | 14 leaves; those listed are slivers at `BackstopGap` |
| 4 to 6 | 0 | the one leaf, the same |
| -0.5 to 0.5 | all | none |

**What may cure it:** the gap along the world's axes is route where the
separation reading proves the pair apart, so the two are one step
(`k_stats::step`) that leaves nothing where the pair is clear.

A curved pair that `door_one` reads clear (`stand_clear`) is not kept in
`CurvedSameSide::apart`, so arm 1 reads it again.

**Done** when the union certifies over -60 to 60 eps, and a pair that neither
reading parts keeps the escalation that it leaves today.
