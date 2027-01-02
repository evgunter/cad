---
id: a-tilted-cut-through-a-lofts-knot-refuses-at-the-least-eps
kind: issue
title: A plane tilted 0.2 or more through a round loft's knot refuses at the least ε: the new edge's hull distance reads in band
status: closed
opened: 2026-12-24
priority: P1
cost: M
closed: 2026-12-29
---

The loft is round, radii 1, 1.4, 1.4, 1 at z = 0, 1, 2, 3, four arcs to a
section, v-degree 2 (`sweep::loft_body`), so its one inner knot is at
z = 1.5, where it is also widest. Intersected with a brick whose lower face
is turned about the `y` axis through (0, 0, 1.5), on main 1ac9d0096e, at
ε 1.37e-12:

```
Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted, error: Escalated {
  check: PlaneNurbsHull, … predicate: "geom_brep::SectionLimbRead::HullSupChart" } })))
```

| slope of the plane | through | ε 1.37e-12 | ε 1e-9 and 1e-6 |
|---|---|---|---|
| 0.05 | the knot | builds | builds |
| 0.2, 0.3, 0.4 | the knot | refuses, margins 2.3e-12, 3.1e-12, 4.8e-12 | builds |
| 0.3 | z = 1.3 and 1.4 | builds | builds |
| 0.2 | z = 1.45 | builds | builds |

The margin is the bound on how far the new edge's spline stands from its
faces, and it reads in the band's gap: two to four times ε. It grows with
the slope, and a cut off the knot stays under it. Which part of the bound
the knot widens is not traced. A level cut at the knot builds at this ε.

**Closed**: the cuts build. The refusals show again on 1ac9d0096e with the
margins above, and on main of 29 December slopes from −0.4 to 1 build at the
three ε. Which change cured it is not known. It is not PR 11224: the main it was
merged into already builds the 0.2 cut. The row
`a_round_loft_is_cut_aslant_through_its_knot`
(`crates/sweep/tests/a_lofts_wall_clipped_or_cut_twice_has_a_volume.rs`) keeps
the 0.4 cut, both halves holding their volumes.
