---
id: the-line-cone-depth-charge-leaves-the-lead-and-cos2-rounding-uncharged
kind: issue
title: The line × cone depth rung's charge holds the shift's rounding only: the rounding of A itself and of cos²α is charged nowhere
status: closed
opened: 2026-11-20
closed: 2027-01-02
priority: P3
cost: M
rides_with: a-line-against-a-cone-forms-its-quadratic-from-the-apex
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

## Reopened (PR 9015's review, 2026-12-18)

PR 9015 (`oneround/line-foot`) first closed this row on the argument
that `cos²α`'s rounding "moves the surface by at most `u` times the run's
reach". That does not hold for a narrow cone: `cos²α` rounded by `u`
moves `sin²α = 1 − cos²α` by `u`, which is `u/sin²α` relative, so the
surface moves by about `u·reach/sin²α`.

**Measured** (PR 9015's review, its cone battery at ε 1e-9, judged at
70 digits against the cone of the stored half-angle with the exact
cosine): 45 readings, a cone of half-angle `1e-5` and radius `1e-2` at
the run, at every place and statement, where main and PR 9015's head
both answer `ConeRoots::Two` with roots up to `2.2e-8` m off the cone,
22 ε. The battery and its oracle are under `review/PR-9015/probes/` on
`oneround/review-line-foot-f7cf7d36` (`bat/tests/cone.rs`,
`oracle_cone.py`).

`line_quadric::ConeCharge::disc_error` (the charge PR 9015 kept, as on
main) has no term in `A`'s or `cos²α`'s rounding. Under Ev's answer on
PR 8299 the remedy is not a further charge but the cone's re-posing,
`work/oneround/a-line-against-a-cone-forms-its-quadratic-from-the-apex.md`,
whose form decides whether `cos²α` is read at all: this row closes with
it, measured on these 45 readings.

## Closed: the quadratic is formed beside the run

`line_cone_quadratic` forms the quadratic about a point of the line beside
the run, and reads each of two roots again at its own place. There is no
charge: what the form rounds to is a few spacings of the apex's distance.

**Measured on the same battery** (8,736 lines at each ε, seven half-angles,
judged at 70 digits): none of the 45 readings is wrong. At 1e-6 no reading
is. At 1e-9 none is with the apex up to 100 km from the run, and 14 are with
it at 10,000 km. At 1.37e-12 none is with it up to 1 km, and 773 are with it
at 100 km and 10,000 km. Those are further off than stored lengths resolve
at that ε.
