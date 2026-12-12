---
id: the-point-lanes-kappa-reorder-has-no-pin-on-the-sphere-arms
kind: issue
title: The point lanes' κ read after the candidate has no pin on the sphere arms, and equal coincident spheres read apart
status: open
opened: 2026-12-07
priority: P2
cost: E
refs: [8476]
---


Found in the delta review of PR 8476 (`heldrecords/held-tangency`,
2026-12-07).

**No pin.** PR 8476 made a relative curvature in the band escalate
(`crates/topo/src/census/point.rs` `separates`, `nondegenerate`), and
read it after the candidate point in `on_sphere` and `sphere_sphere`.
Mutating `separates`' in-band arm to "apart" turns only the skew row
(`census::two_carrier_records::a_true_skew_touch_at_a_small_angle_escalates`)
red: no row pins the sphere arms' κ order or their in-band escalation.

**Equal coincident spheres read apart.** `sphere_sphere` decides
`r₁ − r₂` Zero → `Touch::Apart` before κ (`pm_census_point_radii`), so
two equal spheres whose centres are within the band read apart rather
than escalating. This predates PR 8476.

**A note on the skew lane.** `skew_cylinders` reads κ before the gap,
so a definite miss at a small angle (axes skew by less than `√z`)
escalates on κ rather than reading apart. Deliberate (the feet's solve
has no conditioning there), but the miss is then refused, not stale.

**Owed.** A row per sphere arm whose κ is in the band at a true touch
(escalates, red under an apart mutant), and a reading of equal
coincident spheres that does not read them apart.
