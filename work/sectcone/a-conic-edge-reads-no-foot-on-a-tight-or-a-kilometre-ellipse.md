---
id: a-conic-edge-reads-no-foot-on-a-tight-or-a-kilometre-ellipse
kind: issue
title: A conic edge reads no foot on a tight ellipse (b²/a at or below about twice the escalation) or one of semi-major past about 1e3 m: every site refuses typed
status: open
opened: 2026-12-21
priority: P3
cost: M
---


Found by PR 9734's dual review (both reviewers), filed in its fix pass.

A germ along a circle or ellipse edge is ordered by its site's foot on
the edge's closed conic (`boolean::join::edge_foot_of`,
`crates/topo/src/boolean/join.rs:3990`, through
`geom_brep::CarriedComponent::reads`, `crates/geom-brep/src/pair_section.rs:4071`).
Two domains read no foot at any site; every refusal is typed and none
guesses an order.

- **Tight ellipses.** Where `b²/a` (the least radius of curvature) is at
  or below about twice the band's escalation, every site refuses
  `section_site_foot_bend` (`pair_section.rs:4730`), the flank included.
  Measured by reviewer r1 (runs 50849159315, 50851815936): `(a, b) =
  (1, 1e-4)` at ε 1e-9; `(1e-3, 1e-4)` and `(1e-2, 3e-4)` at ε 1e-6. A
  pose probe at ε 1e-6 (run 50854064723: a tilted boss's ellipse rim in
  a plate's top) builds every op for the six shapes with `b²/a ≥ 2.6e-5`;
  for the seven below about 1.7e-5 the boolean that would mint the rim
  refuses first on the same predicate, in the carried lane. So the limit
  is that lane's own, reached first there.
- **Kilometre ellipses.** Semi-major ≥ 1e3 m refuses
  `curve_carrier_straddle` (as a join coincidence) at 15 of 16 sites as
  written, and at ≥ 3e3 m placed oblique too, at both bands, even at
  aspect 2 (r1); circles read to 1e5 m. Reviewer r2 measured against an
  `f64` re-implementation of the retired turn order: semi-major ≤ 500 m
  orders in all 180 cases per shape (aspects 60 to 1000); at 1e3 m 71
  of 180 refuse; at 1e4 m all refuse; the same at ε 1e-12. Inside the
  session box (`SESSION_BOX_EXTENT`, 1e3) only its edge is reached.

## Done when

Each domain is either read (a foot certified where the conic is that
tight or that large) or held by a row pinning its typed refusal at the
measured bounds, and the bounds stated where the edge lane is
documented.
