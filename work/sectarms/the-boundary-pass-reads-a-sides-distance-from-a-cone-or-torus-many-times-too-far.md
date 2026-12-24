---
id: the-boundary-pass-reads-a-sides-distance-from-a-cone-or-torus-many-times-too-far
kind: issue
title: A section leaves out a wall's side within ε of a cone or torus, whose distance the boundary pass reads 2 to 14 times too long
status: closed
opened: 2026-12-23
priority: P1
cost: M
branch: sectarms/rim-row-distance
pr: 10279
closed: 2026-12-24
---


Found fixing the same reading for limb 3 (#10054, 2026-12-23).

## What happens

`read_section` (`crates/geom-brep/src/ssi/section.rs`) decides whether a
wall's side lies on its partner (`ssi_boundary_on_partner`) by
`Pieces::metres`. For a partner read by its form, that divides `|φ|` by a
bound taken over the whole side's control box in the partner's frame. A
quarter rim's box reaches the partner's axis, where the bound is weakest.

Measured on limb 3's use of the same arithmetic, on the quarter rims of
`crates/geom-brep/src/pair_section/spline_implicit/rim_rows.rs`: 2.000 times
the true distance on the cone, 13.98 on a torus of minor radius 0.1 m.

So a side 0.6 ε off a cone reads 1.2 ε and is not taken as on it. The bound
is an upper one, so no side past ε is taken as on the partner.

## The wrong answers

`pair_section` at ε 1e-9 on 831adfd232 (#10054), whose diff does not touch
this reading; the base was not run. The wall's row `v = 0` stands off the
partner by a uniform `k ε` along `rim_rows.rs`'s quarter rim. The arched
wall also crosses the partner higher up; the leaning one only leaves it, at
slope 0.2.

| wall | k | plane, cylinder, sphere | cone | torus |
|---|---|---|---|---|
| arched | +0.3 | the crossing arc and the row | the same | the arc alone |
| arched | +0.9 | the crossing arc and the row | the arc alone | refuses |
| leaning | −0.9 | escalates | an arc between the two end sides | refuses |

"The arc alone" leaves out a contact within ε along the whole row, and
nothing refuses. A side that reads past ε goes to "in band" or to the root
search, which finds no root on it, so the pass reports nothing there. The
guard that asks the sides themselves (`sides::past_the_band`) runs only
where the section has no component, and here it has one.

The torus also refuses poses the others answer (`ssi_boundary_crossing`).

## On a finished body

Main at 51221fc035, ε 1e-9: a round loft whose rim, of radius 0.225 m,
stands `k` ε off a ring torus or a cone, its wall arched, through union,
intersection and both differences in both orders. Where the section on the
solids' own faces is wrong (the torus at +0.35, +0.4, +0.5 and −0.5 ε, the
cone at +0.7 and +0.8 ε), no op that built was wrong: each volume is right to
its half-width, tier 3 passes, and the rim's edge is there. At +0.35 and
+0.4 ε on the torus both unions and the loft less the torus refuse
(`EdgeUndescribed`). So the defect cost refusals, and no wrong body is known.

## Closed

The distance is read at the foot (`ImplicitForm::foot_metres`): each curved
form factors as `x(2y ± x)`, `y` a polynomial of the curve's point, so the
distance follows from `f/y` and `y` in closed form, and no radial reach is
bounded over a box. The boundary pass and limb 3's `read_stretch_by` both
read it. A side is past the band only where a point of it is
(`Pieces::distance_metres`), so an upper bound alone never says so. The rows
are `rim_off_rows.rs` and `section.rs`'s
`a_circle_reads_its_own_distance_from_a_cone_and_a_torus`.
