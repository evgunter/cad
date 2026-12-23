---
id: the-boundary-pass-reads-a-sides-distance-from-a-cone-or-torus-many-times-too-far
kind: issue
title: A section leaves out a wall's side within ε of a cone or torus, whose distance the boundary pass reads 2 to 14 times too long
status: open
opened: 2026-12-23
priority: P1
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

## What would close it

Limb 3 now reads each of 64 pieces of the stretch over its own points
(`SectionReader::metres_over`). The same reading here, and a row with a side
0.3 to 0.9 ε off a cone and a torus, on both walls. The boundary pass sees many more sides
than limb 3, so its time wants measuring.
