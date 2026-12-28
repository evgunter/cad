---
id: a-curve-by-a-pole-is-read-as-a-graph-in-pieces-longer-than-the-cell
kind: issue
title: A shared curve beside a ball's pole, or beside its own turn, is read as a graph in pieces that do not shrink with the cell, so its pair splits to the budget
status: open
opened: 2026-12-28
---


## Finding

Two bodies, asked as the at-rest gate asks a solid (f64, ε 1e-9, depth 40,
65,536 cell pairs), on `2cf65631c64`:

- **the rod a millionth short of a ball's pole**, united (`crates/mesh/tests/spline_section_trims.rs`,
  `a_rod_a_millionth_short_of_a_balls_pole_meshes_at_a_coarse_delta`):
  refused `Budget`, ball × rod wall, 65,519 splits, 277 s;
- **the ball against the donut turned a quarter**, united
  (`crates/mesh/tests/quadric_pair_sections.rs`,
  `a_ball_against_a_donut_turned_a_quarter_builds_in_both_orders`): refused
  `Budget`, ball × torus, 65,530 splits, 531 s.

Each spends its budget along one stretch of the section the two faces share,
where no cell is certified at any depth and the splits grow by about 2^¼ a
level.

**Neither is close to tangent there.** The rod's section is one branch of a
near-hyperbola beside the pole: the faces' angle along it is 2.6e-3 where it is
nearest the pole, 7.7e-4 away, and grows in proportion to the distance, to
about 0.04 at the far end of the stretch, 8.5e-3 from the pole. The two
surfaces part at second order by the gap that was built in, 1e-6. On the donut
the angle is about 0.09.

**The reading that fails** is the section's own, as a graph over one axis of
the ball's chart (`graph_read`, `monotone_run`). The curve is cut into `PIECES`
= 64 pieces of its span, and every piece in the cell's columns has to advance
one way. Beside the pole a 64th of the span is long: over the middle piece the
azimuth's rate is enclosed by [−12, 1127], and the latitude turns at its end,
so the pieces either side of the turn make one run that turns back. The pieces
do not shrink with the cell, so no depth helps.

## Mended

Where neither axis reads the curve over the span's own pieces, the pieces in
the cell's columns are cut to the columns' width and it is read once more
(`Pieces::cut_to`). The arm, its signs and its bands are as they were.

**Cut from the start, and not only where the span's pieces fail**, it costs
more: up to 891 splits where the span's pieces first take 353. The axes are
tried in order and the first graph is taken, so finer pieces read one over an
axis that parts less.

## Beside it: the loop's edges are read twice for one point

The region's door asks a carrier loop where a point stands (`place_off`, which
names the edge that holds it) and then asks the same edges at that point's foot
on the surface (`contains_beside`, `on_boundary`). They are two points, and
their rows are apart (`ContainRead` and the region's own), so it is not one
reading made twice. A caller that hands the region the first answer would be a
change of its own. Read in the code; the values were not compared.
