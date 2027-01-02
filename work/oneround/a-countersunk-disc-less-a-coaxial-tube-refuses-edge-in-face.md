---
id: a-countersunk-disc-less-a-coaxial-tube-refuses-edge-in-face
kind: issue
title: A countersunk disc less a coaxial tube through its countersink refuses EdgeInFace in one of six operations
status: open
opened: 2027-01-02
priority: P3
cost: M
refs: [11982, 12440]
---

Seed 240 of the solids that the review of PR 11982 drew (`solids`), `f64`, ε 1e-9, read with the code of PR 12440
(0cc38ed46ac). Main at 1968fa25bf refuses it too, `CurvedPierceUnsupported`, before it comes so far.

**The document.** Two full turns about `y`, as (radius, height):
- a countersunk disc: (0.4, -0.5), (2, -0.5), (2, 0.3), (0.7, 0.3), (0.4, 0);
- a tube of slope 1: (1.8, 0), (2, 0), (1, 1), (0.8, 1).

Both are then moved as one, by 0.9097590634976965 about (0.3, 0.5, 0.8) and by (0.1, -0.2, 0.3).

| operation | answer |
|---|---|
| the disc less the tube | `EdgeInFace` |
| the tube less the disc | builds, 1.0995574 |
| the two met, both orders | builds, 0.6597345 |
| the two united, both orders | builds, 10.6091584 |

**Not known**: which edge and face, and whether it refuses unmoved.

**Done when** the disc less the tube builds, at the disc's volume less 0.6597345.
