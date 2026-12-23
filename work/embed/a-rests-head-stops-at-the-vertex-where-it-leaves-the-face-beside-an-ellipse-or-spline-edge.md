---
id: a-rests-head-stops-at-the-vertex-where-it-leaves-the-face-beside-an-ellipse-or-spline-edge
kind: issue
title: A rest's head stops at the vertex's reach where its edge leaves the other face beside an ellipse or a spline edge, so a valid pair is refused in the band
status: closed
opened: 2026-12-22
closed: 2026-12-22
priority: P1
branch: embed/rest-head-edge-any-carrier
refs: [a-rests-head-stops-short-where-the-faces-feet-lie-in-a-sliver-beside-its-trim]
---

Found by `embed/rest-ask-wired`, the rest ask wired on PR 9718.

**The defect.** The head's edge stratum
(`crates/topo/src/clearance/part_distance.rs`, `farthest_from_edge` as PR
9718 builds it) read a line and a circle, and `None` on any other carrier.

**The witness.** `topo::all`
`a_sliver_whose_wall_closes_a_lens_at_one_vertex::at_f64::…_reads_it_in_every_pose`,
refused with the rest ask wired where main reads `Embedded`. The rim
circle (`2v3`) leaves the section plane (face `5v1`) at the shared vertex,
tangent to the section's ellipse. Its feet on that plane fall outside the
ellipse, so the surface stratum cannot take them, and the head stopped at
the vertex's reach, `1.1e-8`. By closed form the rim passes the level at
a chord of `2.398e-4`. Any valid body with an edge leaving a face beside
an ellipse or a spline edge refused the same way.

**Not only a tangent corner.** With the rest ask wired, line edges against
cylinder and cone faces with ellipse trims refuse at ordinary corners:
their feet fall off the trim, so the head gets the vertex's `1.1e-8`
alone, and an edge leaving the ellipse at a sine `q` starts its rest about
`1.1e-8 · q` from the face, in the band for any `q` under 0.91
(`sweep::all` `a_lens_cell_wide_past_its_ball`,
`a_reflex_corner_on_a_cells_side::the_coaxial_seam_…`). Those bodies were
not read here; the shape is the row
`splitting::lens_rest_rows::a_line_leaving_an_ellipse_trim_at_an_angle_is_read_out_to_its_leave`,
sines 0.3 to 0.9, on the ellipse and on a spline. With an edge stratum on
a line and a circle alone its head stops at `1.1e-8` of a leave at
`3.67e-8`.

**Review tier: dual, letter M** (EMBED orchestrator, 2026-12-22, before
any draw): a mistake is a silent wrong verdict, on one function with a
short argument.

## Built (2026-12-22, `embed/rest-head-edge-any-carrier`)

**One reading on every carrier; it replaces the line's and the circle's.**
The stratum bounds the greatest distance from above, so it owes each point
of the piece some point of the edge and not the nearest. With `s` the
affine map of the piece's range `[t₀, t₁]` onto `[s₀, s₁]`, both strictly
inside the edge's span, and `D(t) = c(t) − e(s(t))`:

> `|D(t)| ≤ max(|D(t₀)|, |D(t₁)|) + ½(t₁ − t₀) · sup|D′ − D′(t̄)|`

The argument is at `farthest_from_edge`. It differs from the form the
brief proposed (`|D(mid)|` plus the reach times `|D′|`), which reads a
straight piece leaving an edge at an angle by a box about its middle.

- **What `s` must satisfy for the bound to hold**: that its range lie
  strictly inside the span, past the ends' brackets. Decided on two
  `f64`s, `s₀` and `s₁`, against `inside_span`'s. Nothing else.
- **What the head's length rests on**: that `s₀` be the first end's
  *nearest* foot and `s₁` the last end's on the same branch. A foot a
  little off costs length and a cut. A foot on another branch costs the
  whole head, a refusal: the piece leaves that branch while it is still
  on its own, however finely it is cut.
- **How it is found** (`nearest_foot`): an edge past the level by its
  carrier's clearance (a spline, by its net's box) is `None` at once. A
  line, a circle, an ellipse and an oval have one search, from the point's
  own parameter. A spline is walked over the edge's own span by
  `Curve3::point_walk`: a piece is left only where it is decided past the
  level or past a foot already held, and searched from once its reach is
  within the level. So no branch within the level is passed over, whatever
  the number of spans, and no parameter is read off the stored net (a
  loop run back, or on a turn past its base, has another).
- **What the walk can miss**: it reads 512 pieces at most. A
  parametrisation that all but stalls beside the point can spend them, and
  the foot is then the nearest found so far: a head can be lost there.
- **At every scalar**: `D`, `c′` and `e′` are enclosures over the ranges,
  so the bound holds for every curve an `Interval` edge encloses.
- **A closed edge's seam** is an end of the span: the piece there is the
  vertex's, and a piece whose feet fall either side of the seam reads a
  map the whole way round and is cut.
- **A parametrisation that stalls** costs length: `e′` is still enclosed,
  and near the stall it turns fast against its length.
- **A foot past the span**: the search is held to the span, answers its
  end, and the reading is `None`.

**Measured and turned down on the way.**
- `Curve3::foot_within` for the feet, in `foot_near`'s place and from the
  same seeds: it proves a bracket of the foot and logs an admission, which
  nothing here reads. A near edge costs 697 µs a call for 21 on an
  ellipse, 6.2 ms for 0.88 on a spline of 5 control points and 8.2 ms for
  0.57 on one of 60; the heads it reaches are the same.
- The first foot inside the span, or the first within the level, in place
  of the nearest: beside a corner at a closed spline's seam it is the wrong
  branch's, and the head stops near the vertex's reach.
- 65 places over the span and its two ends, the nearest foot kept: as good
  on every row and no faster on a face (4.0 s for 4.0 on the 120 splines
  below), and a spline of many spans can hide a branch between places.
- `D′` less the slope of the ends' own differences, in place of
  `D′ − D′(t̄)`: the differences carry the coordinates' rounding
  (`2e-16`), varying a little with the piece's length. On an edge leaving
  at `3e-5` that is more than the edge rises over the piece, so two of the
  tongue's heads crept to their budgets.

**PR 9718's bodies, before (`6ec1163e24`) and after**, f64, gate build;
every head stops at the cutter's floor before and after:

| Body | Rests | Heads' cuts | Heads' time |
|---|---|---|---|
| cube | 48 Clear | 3168 → 3168 | 0.051 → 0.041 s |
| pyramid s=1e-3 | 144 Clear | 10352 → 10330 | 1.66 → 1.56 s |
| pyramid s=1e-6 | 144 Clear | 10322 → 10310 | 1.25 → 1.14 s |
| neck 100 band | 48 Clear | 3180 → 3148 | 0.20 → 0.36 s |
| neck 0.5 band | 40 Clear, 8 InBand | 3176 → 3172 | 0.14 → 0.40 s |
| tongue | 84 Clear | 5698 → 5662 | 0.63 → 0.58 s |
| EMBEDCORNER, 48 bodies | 4048 Clear | 261210 → 260688 | |

Times are the fastest of three, alone. No body needs more cuts than before
by more than the last halving's rounding, so no arm of the old reading
earns its place.

**What it costs** (gate build, one box, alone). Per call, in µs, on a
stretch `1e-6` long; "before" is the line's and the circle's old arms, the
other carriers having read nothing:

| Edge | Far, before → after | Near, before → after |
|---|---|---|
| line | 1.2 → 0.8 | 1.2 → 2.1 |
| circle | 4.5 → 1.0 | 4.5 → 8.4 |
| ellipse | 1.5 | 21 |
| spline, 5 control points | 0.5 | 885 |
| spline, 60 control points | 2.3 | 571 |

- **A far edge is refused first**, by a lower bound, on every carrier: a
  circle's by its clearance, with no angle read. Without that bound and
  with a sampled seed the 60-point spline took milliseconds far as near.
- **The necks' heads take 0.30 and 0.31 s where the old arms take 0.15
  and 0.12** on the same box. The edges are not the cost: at least 38,168 of
  the 53,184 edge readings in the necks' pinch row are refused far, and 81% of
  that row's instructions are the placement's. The placement is asked 540
  times for 388, because the bound is looser on an arc beside an arc
  (`c′` and `e′` turn together and are enclosed apart), so pieces the old
  arm took go on to the surface.
- **A face of many spline edges**: a prism on a 120-gon whose top's edges
  are cubics of 13 control points, the top against six walls: 4.0 s of
  heads, for 28.2 s with a sampled seed and no far bound, and 0.31 s with
  the edges lines.
- The sliver's row takes 15.5 s for 21.6 s.

EMBEDCORNER's row and the table's times are the first build's. Re-read
from the nearest foot, the 48 bodies rebuilt in-crate (the junction and the
inflection ruling, `∪`, `∩` and both differences, the box over `(0, 1)`,
`(0, 0.5)` and `(−0.5, 1.5)`, at rest and turned): 4048 of 4048 `Clear`,
260,830 cuts (run once, not committed).

The sliver, four poses at f64 and two at `Interval`, and its ellipse
re-carried on a rational spline: every rest clears, 28 of 28, and the rim's
head reaches parameter `4.52518e-4`, the closed form's leave.

**Sampled**: no head point read as within the level stands past it from a
point found on the face apart from the reading. The sliver's and the
planar bodies' heads against closed forms (`rest_rows::oracle`,
`splitting::lens_rest_rows`); the necks' and the tongue's 180 heads at 20,700
points (`no_head_of_a_neck_or_a_tongue_…`); EMBEDCORNER's 4048 heads at
465,520 points (run once, not committed).

**A body for the wrong branch** (`rest_rows::corner_sliver`): the lens's
shape on a closed cubic with a corner at its seam, a flat cap over a
leaning section with a wall ruled between their rims, built by three Euler
operators. Its cap and section clear at corners of `0.5` and `1.5` radians
and hold against the closed forms. Along the rim's start branch the feet on
the section lie inside it by less than the placement decides, so the head
is read to the section's rim, `sec` of the lean farther: the defect of
`a-rests-head-stops-short-where-the-faces-feet-lie-in-a-sliver-beside-its-trim`,
half a percent at the fixture's lean of `0.1`.

**Mutants**, each with the rows it reds. Rows by function:
`part_distance::rows::` *span* =
`a_piece_is_read_against_an_edge_only_where_its_feet_lie_in_its_span`,
*carrier* = `a_piece_is_read_against_an_edge_on_any_carrier_from_above`,
*stratum* = `a_piece_is_within_the_level_of_a_face_where_one_stratum_decides_it`,
*heads* = `an_edges_heads_end_where_it_leaves_the_level_and_its_rest_runs_between_them`,
*branch* = `a_head_beside_a_spline_edge_reaches_its_leave_on_every_branch_and_turn`,
*terms* = `each_term_of_a_pieces_bound_against_an_edge_is_held`; `rest_rows::`
*pinch* = `the_necks_pinch_is_read_within_the_band_and_the_clear_neck_clears`,
*walls* = `walls_parting_shallowly_from_a_shared_apex_are_read_within_the_band_to_where_they_part`,
*cube* = `the_cubes_rests_hold_against_the_closed_form_distance`,
*planar* = `every_rest_of_the_planar_bodies_holds_against_the_closed_form_distance`,
*sampled* = `no_head_of_a_neck_or_a_tongue_claims_a_point_past_the_level`,
*corner* = `the_rests_beside_a_splines_corner_hold_on_both_its_branches`.

| Mutant | Red |
|---|---|
| the span not checked | span, carrier, stratum, planar |
| the span to the brackets' near sides | span |
| the turn dropped | span, carrier, heads, terms, pinch, sampled |
| the middle read alone | span, carrier, stratum, heads, branch, terms, walls, planar, sampled |
| one end read alone | those, pinch and corner |
| ½ → ¼ | terms (the trapezoid) |
| the ends' distances by `lo` | terms (the edge known to a box) |
| the slope's sign flipped | terms (the creased pair) |
| `span_deriv` asked at `s₀ = s₁` | terms (the segment square to a spline) |
| a head 1% long | heads, walls, cube, planar, sampled |
| the first foot inside the span, from a sampled seed | branch, corner (the head stops `3.8e-9` along, its leave at `1.96e-4`) |
| the first foot within the level, not the nearest | branch |
| the seed read off the stored net, the nearest kept | branch (the turns past the base and run back) |
| the edge stratum on a line and a circle alone | the sliver's row, and `a_line_leaving_an_ellipse_trim_at_an_angle_is_read_out_to_its_leave` |
| no far bound | none: cost alone |

The slope's flipped sign is sound: a component of `D` strays from the ends'
segment by at most `¼(t₁ − t₀)` times the width of `G`'s enclosure there,
the two forms have one width, and half of it is no more than either's
greatest magnitude. What the creased pair holds is that the bound is not
twice what it need be.

The span rows' mutants, and the turn's and the ends', were read on the
quick rows alone: the sliver's and the slotted pyramid's rows were not run
under them.

**A bound that does not certify** (the delta of PR 9718's review):
`piece_farthest_from_carrier` answers `None` where it is not finite, so
`cell_region::Near`'s premise does not hold by an infinity against itself.
Row: `a_piece_whose_distance_does_not_certify_has_none`.
