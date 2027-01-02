---
id: a-face-at-a-small-slope-to-two-lumps-contact-line-builds-a-body-with-an-unrecorded-touch
kind: issue
title: A face that crosses two lumps' contact line at a small slope builds a body with an unrecorded touch
status: open
opened: 2027-01-02
priority: P1
cost: M
---

**A wrong answer on main, at the least ε, with planes alone.** One operand is two prisms that touch along a line (their union, both edges recorded). The other has a plane face that crosses that line at a slope `s`. Where `s` is 1e-6 or less at ε 1.37e-12, `x ∩ y` and `x − y` return a body that tier 3 passes and tier 3′ refuses: `UnrecordedContact { VertexOnEdge }`, or `CensusUndecidable` on the two solids' touch. It holds two vertices 10 to 8,200 ε apart where the line meets the face.

**Measured** (`zz_two_rings`, on `oneround/order-and-ring-probes-never-merge`): five poses, four turns of the face about the line, five ops, 100 to a slope.

| `s` | body, sound | body, tier 3′ refuses | `Escalated` | `CoincidentWedges` | `ResultInvalid` |
|---|---|---|---|---|---|
| 1e-2, 1e-4 | 80 | 0 | 0 | 20 | 0 |
| 1e-5 | 36 | 0 | 55 | 9 | 0 |
| 1e-6 | 16 | **22** | 25 | 31 | 6 |
| 3e-7 | 16 | **28** | 10 | 40 | 6 |
| 1e-7 | 16 | **32** | 0 | 46 | 6 |
| 1e-8 | 16 | **32** | 0 | 48 | 4 |

The sound ones at 1e-6 and below are all at rest, where both edges round alike. In the other four poses, from 1e-7 down, every `x ∩ y` and every `x − y` is the wrong body, and the other three ops refuse. At ε 1e-9 none is wrong down to 1e-8, where all refuse in the band. Volumes are right to 6e-14 throughout.

**What makes it.** Each lump's edge is crossed on its own, and each crossing stands off the model's by its own rounding over the slope. `ring_groups` (`crates/topo/src/boolean/vtxfac.rs`) tells whether the two pierces are one by the distance between their points. In the band it refuses; past it, it mints a ring for each. Both points are on both lines and on the face to the rounding, so each vertex is right by itself, and the touch between the lumps is left with no record.

**Not shown**: that one ring would cure it. The 20 that refuse `CoincidentWedges` at every slope are another matter.

**Where to start**: two pierces of one face are one where the edges run together between them, which the contact's own record says, and not where their points are near.

**Done when** the table has no body that tier 3′ refuses, with a slope of 1e-7 as a row.
