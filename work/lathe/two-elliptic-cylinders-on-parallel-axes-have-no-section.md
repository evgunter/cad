---
id: two-elliptic-cylinders-on-parallel-axes-have-no-section
kind: issue
title: Two cylinders on parallel axes, one of them elliptic, have no section, so two posts leaned one way do not unite where they overlap
status: open
opened: 2026-12-24
priority: P2
cost: M
refs: [a-round-edge-that-meets-an-elliptic-cylinder-has-no-roots, an-elliptic-cylinder-has-no-section-with-a-curved-surface]
---

Cut from `a-boolean-cuts-no-elliptic-cylinder-wall` and
`an-elliptic-cylinder-has-no-section-with-a-curved-surface` on 2026-12-24.

Two walls ruled along one vector, either of them elliptic, meet in rulings,
at the common points of their two sections: the roots of a quartic in the
section plane, four at most. `geom_brep::intersect::route`
(`crates/geom-brep/src/intersect.rs`) and `pair_section`'s `arm`
(`crates/geom-brep/src/pair_section.rs`) refuse the pair as not built. It is
two posts leaned one way that overlap, and a post in a wider hole along its
own vector. Where the walls touch, `tangent_locus` reads the ruling. The
posts' rims need `a-round-edge-that-meets-an-elliptic-cylinder-has-no-roots`
first.

## Done when

Two leaned posts along one vector, overlapping, one inside the other and
touching, are united, cut and intersected, their volumes the common area of
the two sections by their length, against a quadrature of the sections.
