---
id: pick-follow-ups-from-the-exact-sign-re-review
kind: issue
title: The exact-sign pick's loose ends: the filter's out-of-range doc, a second spelling of the unit roundoff, the 390 on-triangle ties unexplained, the f64 sliver guard
status: open
opened: 2026-12-01
priority: P3
cost: E
---



Left by the re-review of `vgeom/pick-band` (PR 7928, merged at
`d4610613e0`), which found no MAJOR. Four small items:

1. **The filter's out-of-range loss is undocumented.**
   `crates/geom-core/src/exact.rs:568-570` (`line_side`) puts the loss
   outside the doc's coordinate range only on the expansion's product
   residual. The filter arm fails there too: a Python fuzz of 300k draws
   gave one wrong sign, with a dir component ~6e-190 and coordinates
   ~1e-121, where products go subnormal and the relative bound fails.
   It is reachable only through the Python door (a dir below ~2^-300).
   Say so beside the range, or refuse such a ray at the door.
2. **A second spelling of one constant.** `exact.rs:587` writes
   `f64::EPSILON / 2.0` where `geom_core::running::UNIT_ROUNDOFF` exists.
3. **The 390 "on-triangle" ties are not explained by a concrete ray.**
   PR 7928's corpus classification puts 390 of the 1,260 rays main
   answered and the head refuses in a class described as "an axis ray
   along a face boundary in its plane, with a later crossing exactly on
   a front triangle". That description does not cohere: a ray in a
   face's plane has all three sides zero, so it misses that face. Dump
   one of these rays and say which class it really is. The stakes are
   low, because these rays refuse rather than answer wrong.
4. **One f64 decision remains in membership.** The `nn > 0` degeneracy
   guard (`crates/editor-core/src/resolve/pick.rs` ~2455) could leave a
   hole about u·D wide on a near-sliver whose f64 cross product rounds
   to exactly zero. This belongs with
   `a-slivers-normal-rounds-past-the-admission-floor`; fold it in there
   if that row takes it.

Also non-gating: geom-core's `a_lines_side_of_a_segment_is_the_exact_sign`
checks the filter against `triple_product`, the same expansion
`line_side` escalates to, so it cannot catch an expansion bug. The
editor-core vertex rows' i128 oracle is the independent check.
