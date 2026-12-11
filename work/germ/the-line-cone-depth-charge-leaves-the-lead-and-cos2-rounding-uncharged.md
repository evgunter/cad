---
id: the-line-cone-depth-charge-leaves-the-lead-and-cos2-rounding-uncharged
kind: issue
title: The line × cone depth rung's charge holds the shift's rounding only: the rounding of A itself and of cos²α is charged nowhere
status: closed
opened: 2026-11-20
priority: P3
cost: M
closed: 2026-12-11
---


Found by the review of PR 7184 (GERM's one line × cone rule set).

## What

`geom_brep::curve_face::line_quadric::line_cone_roots` decides `line_quadric_cone_depth` on
`Centred::charged(disc)`, which moves `disc = B² − AC` toward zero by the rounding the shift brings
into `B` and `C` (the moved offset `w₀ + d·shift`, `rounding_charge(far·near)` and
`rounding_charge(far·|d|)`). Two roundings it does not charge:

- `A = (d·â)² − |d|²cos²α` itself, about `3u·|d|²`, which `C` multiplies in `A·C`;
- `cos²α`, read once as `half_angle.cos().powi(2)`, which every coefficient carries.

Near a generator `A` is small, so its own rounding is a large part of it. The review's exact-arithmetic
probe put the total discriminant error at up to 3.2× `charged`'s bound there, never flipping a
decided sign; GERM's own probe for PR 7184 (about 490k poses, near-generator and near-tangent, origins
out to 1e7) measured it at 0.34× the bound and found no wrong sign. The wall's and the sphere's
`charged` (`line_wall_roots`, `line_sphere_roots`) leave their `A` uncharged the same way.

## The fix owed

Charge `A`'s rounding and `cos²α`'s into `Centred::charged`, stated as the
depth rung's audit row states its margin (`docs/predicate-dimension-audit.md`),
with a row whose pose the uncharged form decides wrongly, if one exists.

## Closed (`oneround/line-foot`, 2026-12-11): no further charge is owed

The two roundings this row asked to charge are well conditioned where
they are decided:

- `A = (d·â)² − |d|²cos²α` is formed from the direction and the axis
  alone, so its rounding is a few `u·|d|²`. It is decided first, by the
  lead rung, levered at the run's reach: past that rung `|A|/|d|²` is at
  least `ε/run`, so `A`'s rounding read at its lever is `u·run`, a short
  chain on an in-box length, which the run's admission rule covers.
- `cos²α` rounds by a relative `u`, the same in every coefficient: a
  relative perturbation of the half-angle by `u`, which moves the surface
  by at most `u` times the run's reach, again the coordinates' floor.

What the depth still charges (`line_quadric::ConeCharge`) is the
formation's rounding at the apex's distance: the quadratic is read from
the line's datum (`oneround/line-foot`), but its coefficients are formed
from the datum's offset from the apex, which a narrow cone puts far from
the run (half-angle `1e-7` at radius 1: `10⁷` m). Read uncharged, that
offset made `tools/tess-meter`'s near-cylinder frustum wedge
(`r1_mesh5_reach`) refuse `NegativeVolume` at its finish, a body main
builds; so the charge stays until that formula is re-posed (the cone read
about a point of its own beside the run), which is the parent census
row's, not this one's.
