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

- **What `s` must satisfy**: that its range lie strictly inside the span,
  past the ends' brackets. Decided on two `f64`s, `s₀` and `s₁`, against
  `inside_span`'s. Nothing else is owed: they are feet read in closed form
  on a line or a circle and found by a few Gauss–Newton steps elsewhere
  (`foot_near`), and a poor one only costs length.
- **At every scalar**: `D`, `c′` and `e′` are enclosures over the ranges,
  so the bound holds for every curve an `Interval` edge encloses.
- **A closed edge's seam** is an end of the span: the piece there is the
  vertex's, and a piece whose feet fall either side of the seam reads a
  map the whole way round and is cut. A closed spline's sampled seed can
  take the seam's far side, so its search is also started from each end.
- **A parametrisation that stalls** costs length: `e′` is still enclosed,
  and near the stall it turns fast against its length.
- **A foot past the span**: the search is held to the span, answers its
  end, and the reading is `None`.

**Measured and turned down on the way.**
- `Curve3::foot_within` for the feet: it proves a bracket of the foot and
  logs an admission, which nothing here reads. The necks' heads took two
  to three times as long and the sliver's row passed a minute.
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

Times are the fastest of three, alone. Where it costs more is a face with
arc edges: a foot on a circle is read through its angle, once per edge
and piece, where the closed form it replaces read a far arc off with no
trigonometry. No body needs more cuts than before by more than the last
halving's rounding, so no arm of the old reading earns its place.
EMBEDCORNER was read before the feet on a line or a circle were taken in
closed form, a change of cost and of roundings alone.

The sliver, four poses at f64 and two at `Interval`, and its ellipse
re-carried on a rational spline: every rest clears, 28 of 28, and the rim's
head reaches parameter `4.52518e-4`, the closed form's leave.

**Sampled**: no head point read as within the level stands past it from a
point found on the face apart from the reading. The sliver's and the
planar bodies' heads against closed forms (`rest_rows::oracle`,
`splitting::lens_rest_rows`); the necks' and the tongue's 180 heads at 20,700
points (`no_head_of_a_neck_or_a_tongue_…`); EMBEDCORNER's 4048 heads at
465,520 points (run once, not committed).

**Mutants**, each red on:
- the span not checked, and `s` allowed to the brackets' near sides:
  `a_piece_is_read_against_an_edge_only_where_its_feet_lie_in_its_span`,
  `a_piece_is_read_against_an_edge_on_any_carrier_from_above`, the
  sliver's row;
- the turn dropped: those first two, the heads' row, the necks' pinch and
  the necks' sampled row;
- the middle read alone: those two, the heads' row, the shallow walls',
  the sliver's, the planar oracle and the sampled row;
- one end read: the same but the any-carrier row, and the necks' pinch.
