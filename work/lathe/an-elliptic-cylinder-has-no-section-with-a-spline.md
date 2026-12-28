---
id: an-elliptic-cylinder-has-no-section-with-a-spline
kind: issue
title: An elliptic cylinder has no section with a spline face
status: open
opened: 2026-12-28
priority: P2
cost: H
refs: [a-round-edge-that-meets-an-elliptic-cylinder-has-no-roots]
---

Cut from `an-elliptic-cylinder-has-no-section-with-a-curved-surface` on
2026-12-28. **P2**: it takes a drawn spline and an arc extruded at a lean in one
Boolean, and no document is known that has the two. A spline against a round wall
is built.

`geom_brep::intersect::route`
(`crates/geom-brep/src/intersect.rs`) and `pair_section`'s `arm`
(`crates/geom-brep/src/pair_section.rs`) refuse the pair as not built. The wall's
enclosures, its one-point Hessian and its path series are there for the march
(`crates/geom-brep/src/ssi/enclose.rs`, `jet.rs`).

**A reader's fault that no Boolean shows.** `elliptic_wall::nearest` handing its
greater length for the lesser turns a row of its own red and no Boolean: near the
wall the two are one length to rounding, and it is near the wall that a Boolean
is decided by it. Its other half, a floor in `conic_elliptic` that is not in
metres, builds with a disc a few ε inside a slender post, which is undecided, and
is held by
`a_disc_a_hair_inside_a_post_is_told_by_how_far_in_it_is`
(`crates/sweep/tests/a_round_drill_crosses_a_leaned_post.rs`).

## Done when

A spline face through a leaned post classifies and carries, and combines with it in
all four ways against a quadrature.
