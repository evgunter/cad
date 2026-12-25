---
id: circle-root-walks-decide-sides-on-the-bare-residual
kind: issue
title: The circle-root subdivision doors decide a piece's side, the ON test and the bisection on the residual's bare value, with no rounding bound
status: closed
opened: 2026-10-10
closed: 2026-12-24
priority: P3
cost: E
refs: [degree-2-subdivision-doors-carry-no-root-slack-meter, 4522]
---


Found by the sweep of PR 4522's fix pass (the ruling charts), which
charges this rounding on its own residual.

## What

`circle_roots::certified_subdivision` decides each cut's side, the ON
test at a bisected root, and the bisection's own steps on the
`residual` closure its caller hands it, read as an exact value. Its
callers hand it the bare `f64` evaluation:

- `circle_torus::circle_torus_roots` (`circle_torus.rs`, the
  `half_angle_roots` call): `geom_brep::implicit_residual(torus, …)`;
- `conic_quadric::conic_quadric_roots` (`geom-brep/src/curve_face/conic_quadric.rs`, both
  `half_angle_roots` calls): `geom_brep::implicit_residual(surface, …)`;
- `ellipse_torus::torus_walk` (`ellipse_torus.rs`, the
  `certified_subdivision` call): the same.

Each now carries a `RootSlack` meter, whose running bound
(`conic_quadric_residual`, `conic_torus_implicit`,
`conic_torus_residual`) charges a located root's own rounding; the
sides are not charged. A cut whose residual's rounding is past the
band's zero can read a definite side the exact value does not have,
and a monotone piece's two ends then disagree with its root count.

## The shape of a fix

The ruling charts (`section_cert/ruling.rs`, `shrunk`) decide every
sign on the value less its running bound; the same `Rounded` residual
the meters already compute could feed the walk's `residual` closure
shrunk, as there. Measure first: the band's zero is far above the
residual's rounding except at ε 1e-12 on large reaches, where the
meters already refuse most such poses.

Moved from HONEROOT to GERM on 2026-11-20, by `git mv`, when HONEROOT merged into GERM: HONEROOT held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one GERM carries.

- 2026-11-24 (sectcone, PR 7637): the ruling charts named under "The shape of a fix" (`section_cert/ruling.rs`, `shrunk`) are retired; the cone pairs are the section value's sweep (`geom_brep::pair_section::ruling`), which decides its signs at the band through `k_stats`. The precedent the fix cites is gone; the walk's own question stands.

## Closed (2026-12-24, tracker clean-up): not wanted

The fix asked for shrinks the residual by its running rounding bound. DESIGN `[simple.conditioned]` (Ev's rule on PR 8299) has nothing at `f64` charge its rounding: an ill-conditioned formula is re-posed instead. The walks against a torus, a sphere and a wall now step a distance (`conic_distance::walk`, PR 9591). The cone's half-angle ladder is left, whose re-posing is held by `work/oneround/site-rounding-charges-owed-a-re-posing.md`.
