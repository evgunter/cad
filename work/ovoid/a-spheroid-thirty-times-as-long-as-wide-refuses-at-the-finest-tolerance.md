---
id: a-spheroid-thirty-times-as-long-as-wide-refuses-at-the-finest-tolerance
kind: issue
title: At ε 1.37e-12 a body on a spheroid of thirty to one or more refuses as undecided where both its spheres pass
status: open
opened: 2026-12-26
priority: P3
cost: M
---


Measured by both reviewers of PR 11690 at ε = 1.37e-12, on bodies that
are sound. Each refusal is honest: a margin undecided, or a named kernel
limit. The spheres of either radius pass each of them.

- `f64`: from thirty to one, 96 of 540 bodies: `VolumeUncomputable` (an
  enclosure of ±5e-11) and `AnalyticRung3` with `KernelLimit`. Radii of
  5 by 50 refuse too, and a high zone at 1 by 10 once it is turned onto
  a slanted axis (its volume undecided).
- `Dual64`: at a hundred to one, 42 of 135. `Sym<f64>`: there, 18 of 27.
- `Interval`: at a hundred to one, 31 of 90; and at ten to one, 4 of 20,
  each turned by 1 rad: at 10 by 1 the zone, the high zone and the bud
  (the pcurve's `Envelope`), at 1 by 10 the high zone (its volume).

At ε of 1e-9 and 1e-6 all of these pass, to a hundred to one.

**Done when** the four readings that stop (the closed-form volume's
enclosure, the edge certificate's third rung, the pcurve's envelope and
its class gates) meet the sphere's margins at a hundred to one, or the
ones that cannot say so where the kernel's range is stated.
