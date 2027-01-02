---
id: a-place-entered-through-from-f64-reads-as-a-constant-at-sym
kind: issue
title: A place entered through from_f64 reads as a constant at Sym, and the gate files it as one
status: open
opened: 2026-11-21
priority: P2
cost: M
---


Found by `a-place-is-an-f64-argument-answered-on-the-value-channel`'s fix pass (both reviews of PR 7250). A place, DL5.2 (`crates/geom-core/README.md`), is an `f64` the code chose to evaluate at; it is handed to an evaluator as an `f64` (`geom`'s `eval_at`, `deriv_at`, `eval_in_span_at`), whose one step to the scalar is opaque at `Sym`, so a re-valuation at other values of the unknowns refuses rather than reading at a point chosen for the nominal ones. The sites below enter such a point through `from_f64` instead, an exact literal at `Sym`, and `scripts/gates/from-f64-sites.tsv` files each as a `constant`, since the gate has no class for a place. Its notes say what each is ("a point the partition chose", "midpoint", "a point the chain chose").

`from-f64-sites.tsv` rows, by file and argument:

- `geom-brep/src/pcurve_cache.rs` `l`: a line's critical parameter, "a place in the span to read the distance at".
- `geom-brep/src/pcurve_cache/closed_bound.rs` `mid`, `t` (the span's midpoint; a grid point of the span's outer ends); `h` is a half-width, a bound, not a place.
- `geom-brep/src/pcurve_cache/projected.rs` `a`, `b`, `s0`, `s1`, `f64::from(k) / f64::from(cuts)`: partition breaks, "a point the partition chose". `v` is already filed as `launders`.
- `geom-brep/src/ssi/certify.rs` `geom::mid_param(a, b)` (a refined span's midpoint, where the chain box's axis is read and then stored in the box: a choice of direction, so this one may be data rather than a place), `mid` (a chain box's midpoint), `tb` (an interior point limb 2's subdivision chose).
- `topo/src/splitting/spline_arc.rs` `m`: a piece's middle parameter, `self.curve.eval(T::from_f64(m))` under `T: Decide` (admits a dual), stored in `PieceBall.on`: trace whether the ball is kept before moving it.

Moved by that fix pass, so off the list: `ssi/certify.rs` `w.mid` (`probe_tube_chart`'s window midpoint, now `deriv_at`).

Not done there, and why: giving the gate a `place` class would bless the spelling a place should not have. The fix is each site through a place-taking evaluator, which takes the row off the gate; where no such evaluator exists for the type (a ruled cell, a projected partition piece), the row says which is needed.

## The gate's entries, 2026-11-24

`from-f64-is-split-by-where-the-number-comes-from` retired the gate's `constant` class and read every listed site against DL5.2's four sources. The places are now listed `owed` to this row in `scripts/gates/from-f64-sites.tsv`, each with its function. Beside the sites above, the reading found these, which the old list also filed as constants:

- `geom-brep/src/certify.rs` `held_station`: an interior station `schedule_param` computes at `f64` from the domain's ends.
- `geom-brep/src/edge_wedge.rs` `WedgeWalk::around_circle` (`phase`): a station on the rim, kept in a `Station`.
- `geom-brep/src/pcurve_cache/stated.rs` `iso_net` (`t`): an end of the domain an iso line is read at to build its net.
- `geom/src/cover/readings.rs` `spline_pieces` (`cut`; `cover_over` when listed): a spline window's interior cut.
- `geom/src/curves/nurbs.rs` `derivative_at` (`at`) and `sweep/src/skin.rs` `read_tangent` (`at`): the caller's `f64` parameter entered to seed a poison value and to evaluate the path.
- `topo/src/replace_face.rs` `mid_domain_normal` (two): the domain's centre a chart normal is read at.

Off this row: `projected.rs` `f64::from(k) / f64::from(cuts)` is `Real::count_ratio(k, cuts)` now. It is a dyadic fraction of a count, the same at every valuation, where `a`, `b`, `s0`, `s1` beside it are breaks a partition chose from values.

2026-12-04, PR 8169: `Real::count_ratio` is gone; that cut is `T::integer(k) / T::integer(cuts)`, the share formed at `T`.

## Sites main added while PR 7721 was open (its merge of main, 2026-12-02)

Main still filed these as `constant`; each is a place, listed `owed` here:

- `geom-brep/src/pcurve_cache/projected.rs` `clip` (`k_lo`, `k_hi`): a projected image's piece breaks on its unit piece parameter, the clip of a span to its piece.
- `sweep/src/loft.rs` `segment_pieces` (`u`, `s`): a crease value of the compatible strip's `u` knots where a line section is cut, and a crease's place on its sub-arc, `u·m − k`.
- `topo/src/pcurves_rings.rs` `pick_reference` (`s`): a ring's sample on its row's span, the middle of one of `REFERENCE_SAMPLES` equal parts. It is the fraction `(2j + 1) / (2n)`, so `Real::count_ratio` would take it if question 1 of `the-from-f64-split-leaves-five-questions-dl5-2-does-not-settle` keeps that door for stations.
  - 2026-12-04, PR 8169: done, off this row. It is `T::station(entry, exit, 2j + 1, 2·REFERENCE_SAMPLES)`, a station of the row's span formed at `T`.

## 2026-12-04: the same two sites at a dual (PR 8165's chain trace)

`sweep/src/loft.rs` `segment_pieces` (`u`, `s`) is the last reader of
`skin::crease_columns`' `f64` crease values: `sub_arc_walls` hands them
on as the wall cuts and each re-enters as `T::from_f64`. At a dual that
claims a zero tangent for the knot. It is true while the knot is
structure (the skin places its joints at `geom_brep::sub_arc_joint(k,
m)`), and that rests on a comment at the site, not on a type: a strip
whose `u` knots carried a tangent would have it dropped here with no
error.

**2026-12-20 (`boxfinish/place-node`, PR 9653): the premise corrected.**
"whose one step to the scalar is opaque at `Sym`" no longer holds as
stated. A place the code chose enters through `Real::from_place`, at
`Sym` a node of its own that a read over the box takes at its number
while the identity test and re-valuation keep it an unknown. The
`geom::places` evaluators' step stays opaque (`from_computed`, class
`found`), because they are also handed feet and iterates. So a site
here that enters a chosen point goes to `from_place` (through a
private step the gate lists), not to the evaluators' step; one that
enters a found value goes opaque. The literal these sites use now is
what lets the identity test prove a zero through the number.

## 2026-12-24: where a corner is divided

- `topo/src/star/walk.rs` `Sector::divided` (`angle`): the turn from a
  corner's edge that `star::place` put a divider at, chosen on the value.
  Any turn it could pick divides the corner, so a re-valuation may keep it
  while the corner still holds it.

**2026-12-25 (PR 10418):** one more site, `geom::NurbsCurve3::cut_to`
(which `topo`'s chords and STEP import cut by): the shift of an end onto a knot a rounding away, a
difference of two `f64` parameters.

**2026-12-27:** `Sector::divided` writes its turn as a share of the whole
turn, `T::tau()` times the literal. The share is still a place entered as
a literal, and the site stays on this row. What it mends is a quarter or
an eighth of a turn, whose sine and cosine the symbolic tier knows and
which was `f64`'s π/2 or π/4, whose it does not.

## 2026-12-27: a ray's torus crossings, two sites

`topo/src/solid_contain/torus_ray.rs` enters a turn of the ray's quartic
(`line_torus_turns`' `f64`) in `elevation`, where the tube's side is read,
and in `crossings`, where the turn is kept as an end of a crossing's
stretch. No evaluator of a line at an `f64` place is asked there yet.
