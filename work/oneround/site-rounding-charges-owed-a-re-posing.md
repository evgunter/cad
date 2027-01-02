---
id: site-rounding-charges-owed-a-re-posing
kind: issue
title: Every rounding charge left at f64, and the units that remove them
status: dispatched
opened: 2026-11-02
priority: P1
cost: H
refs: [8299, 6329, 7523]
branch: oneround/charges-census-2
---

Every production site that still holds, combines or decides a rounding bound
at `f64`, and the units that remove them. The rule is `[simple.conditioned]`
and `crates/geom-core/README.md`, "Float rounding": a formula is posed
well-conditioned and then computed as if exact, so a charge goes with its
formula's re-posing, and one that the admission floor covers is only deleted,
with its family's test read at `Interval`. No unit adds a door to
`geom_core::running`, and a class of valid bodies that a unit newly refuses is
reported before it lands.

`scripts/gates/bare-rounding-allowlist.sh` finds the sites by their
`bare-rounding:` marks. Read on 2026-12-27 at `dbec2bbc876`: 140 marks, 3 of
them documentation, so **137 sites**, each read with its callers (found by
grep). PR 11880 has since taken out `topo::solid_contain`'s 4, PR 11767
`topo::census`'s 2, and U7's parallel is re-posed. The gate cannot see a bound
that is carried through `Rounded` arithmetic, or a count of float spacings, so a
unit reads its family's code and not only its marks.

## The units

A unit gets its own row when it is dispatched, or when its band is P0 or P1.

| unit | sites | cost | band | waits on |
|---|---|---|---|---|
| U1 a cone's ruling sweep | 9 | H | P0 | nothing: `a-cones-rulings-are-measured-from-its-apex-so-a-slanted-hole-through-a-drafted-boss-is-refused` |
| U2 a conic against a plane, wall or sphere, squared over `2r` | 35 | H | P1 | nothing: `a-conic-against-a-wall-or-a-sphere-is-decided-by-a-squared-form-over-twice-the-radius` |
| U3 a conic against a cone, and the running point | 21 | H | P2 | U8, for `running_point`; see below for the cone's stored form |
| U4 a line against a cone | 4 | H | P1 | `a-line-against-a-cone-forms-its-quadratic-from-the-apex`; see below |
| U5 the conic form's supremum on a projected row | 3 | M | P2 | U2 |
| U6 extents and the cone's cover read off `ConicPoly` | 7 | M | P2 | U2 |
| U7 pcurve incidence | 12 | H | P2 | U3's conics held near their arcs; see "With the charge off" |
| U8 a pair of curves | 10 | H | P2 | nothing, but for `one_curve_gap` |
| U9 a cylinder's ruling sweep | 3 | M | P2 | nothing |
| U10 a carrier stored far from its arc | 5 | M | P3 | nothing |
| U11 a torus's square arms | 2 | M | P2 | a design question, on `a-far-stated-square-walls-trace-rounding-drifts-its-fold-past-the-band-over-a-definite-sine` |
| U12 single sites | 8 | E each | P3 | nothing |
| U13 sites that charge nothing in production | 4 | C | P4 | nothing |
| U14 poses read at rounding's zero | 5 | M | P3 | a design question each |

Outside the units: `topo::cell_region`'s `CHART_ROUNDING`, 1 site, on
`a-spline-faces-door-is-placed-past-a-floor-because-it-reads-at-f64`; and
`geom_brep::ssi::compensated`, 1 mark, which is exact arithmetic and owes
nothing.

**What a user meets today.** No wrong answer was found that a site here
causes. Two refusals of shapes that can be built were measured, on U1's and
U2's rows. For the rest nothing was seen, and only U3 and U9 were asked.

## What each unit's lane needs

- **U3.** `curve_face::conic_quadric` (`deflated`, `apex_spread`), `implicit`
  (`running_offset`, `conic_cone_residual`), `geom`'s `cone_slope`
  (`running_sin_cos`) and `curves::conic` (12, the running point and its
  offsets). The ladder's `cone_noise` and `ConicPoly::half_angle_rounded` go
  with it. `running_point` has one other caller, `curve_pair::pose`'s
  `level_on`, so its sites close when U3 and U8 have both landed. A tilted
  circle of radius 0.7 m across a cone of half-angle 0.29°, 300 m from the
  origin, is refused at ε 2e-12 (`ConeRootSlack`) and answered at the origin;
  the cause was not isolated. *Whether it waits on the cone's stored form*:
  by reading, no. The form is `(w·a)² − |w|² cos²α` with `w` from the apex;
  read as a distance from a circle of the cone beside the conic, the apex
  enters once, through that circle's height, and is not squared. Related:
  `a-cones-posed-pair-charges-its-ulp-by-hand`.
- **U4.** `curve_face::line_quadric`'s `ConeCharge`. The same reading removes
  it for a cone whose apex is inside the rounding reach. Its row's own
  pose, a half-angle of 1e-7 with the apex 1e7 m off, is past the reach, and a
  circle found from that apex stands a rounding of 1e7 m off its place, so that
  class does wait on the stored form. No door asks an apex to be inside the
  reach (the README's *Not yet* under "Stored lengths").
- **U5.** `implicit::conic_torus_form` (2) and `pcurve_cache::projected`'s
  `segment_form_sup`. An upper bound on an enclosure, so owed the read at
  `Interval` or a distance form. There the charge counts one rounding twice:
  `a-rounded-enclosure-and-its-first-order-charge-hold-one-rounding-twice-at-interval`.
  PR 8520's `TorusPose`, a composite set up about a point of the tube's core,
  is a well-conditioned form of the torus's.
- **U6.** `polynomial`'s `extent_rounded` (6) and `geom::cover`'s
  `Rulings::least_off`. Related rows:
  `the-whole-turn-readings-re-expand-the-polynomial-about-the-centre`,
  `the-torus-jets-centre-held-bound-carries-the-heights-flat-charge`,
  `an-extent-roundeds-wide-window-misjudge-charge-has-no-row`,
  `conicpolys-general-phase-arms-are-dead-once-the-position-is-written-at-the-anchor`.
- **U7.** `pcurve_cache`'s `incidence::anchored` (10), `charged_distance`,
  and `lifted`'s `beside_rounding`, on
  `a-lifted-rows-shift-rounding-is-charged-by-no-reader`.
- **U8.** `curve_pair::pose` (8: the line and conic routers, `apart_charge`,
  `one_curve_gap`, `coplanar_ellipses`, `up`, `level_on`'s two) and its
  `window` (2). `coplanar_ellipses` and `local_taylor` only wrap a value and
  charge nothing. `one_curve_gap` stays while an ellipse is held on its arc,
  whose semi-axes nothing bounds:
  `the-one-curve-readings-charge-reads-one-far-ellipse-as-two-curves`. The
  routers: `the-line-router-charges-its-margins-with-world-origin-noise`,
  `the-line-conic-router-reads-its-projections-from-the-lines-carrier-origin`.
- **U9.** `pair_section::ruling`'s `RuledCylinders` (`root`, `charge`). Its
  charge is the common perpendicular's foot, good to a roundoff of how far off
  it stands, over the axes' sine. The re-posing reads the meetings from a point
  of the axis near the region. 36 crossings, from 1 to 1e-8 rad, at the origin
  and 300 m out, at ε 1e-9 and 2e-12, all answer.
- **U10.** `carrier_resolution`, `boolean::join`'s `carried_site_refusal`,
  `chord_join`'s `section_pin_refusal`, `ring_path`'s `resolution` and
  `path_resolution`. The first three only word a refusal; `ring_path`'s make a
  reading stand down.
- **U12.** `extent`'s `turn_lever`; `intersect`'s `pair_bound`;
  `carrier_image`'s `RESOLUTION_ULPS`
  (`the-wall-images-foot-resolution-counts-ulps-at-the-walls-point`);
  `chart_singularity`'s `sum_walk`, owed the read at `Interval`;
  `topo::cover`'s `holds_points`; `NurbsCurve3::cut_to`, which goes if its
  caller states the knot; `topo::injective`'s `few_ulps`
  (`the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps`,
  `a-curve-sides-end-is-run-on-to-its-edges-by-a-count-of-ulps`); and
  `mesh::validate`'s `rounding_allowance`
  (`the-winding-read-charges-its-normal-at-the-corners-distance-from-the-origin`).
- **U13.** `implicit::conic_quadric_residual` (3), which only its own tests
  call, and `topo::props`' `fold_order_bound`, a test oracle.
- **U14, each a design question.** Each asks whether something is exact, and at
  the band there is no answer: the fact has to be stated by the sketch, or held
  by the construction. `mate::value`'s `chain_turns` (a gimbal's pole);
  `ssi::certify`'s `FRAME_ROUNDING` (a lifted frame read at its midpoint);
  `intersect::conic_arc`'s `parabolic` (an exact parabola);
  `mesh::chart_table`'s `passed_by`; and `curve_pair::pose`'s `rootless` (a
  touch drawn exact is stored as a lens of its rounding). The last was argued
  in full; the other four are read as the same and were not put to designers.

## With the charge off

Six charges were each switched off on main (2027-01-02, at PR 11880's merge),
and the fast rows of `geom-brep`, `topo` and `sweep` run at the least ε and at
1e-9: 13,982 rows, all passing with the charges on. The slow set was not run.

| charge | rows that moved | what it says |
|---|---|---|
| U7 `charged_distance` | three rows of near-parabolic cone sections; `a_turned_sliver_validates_and_measures_its_own_volume` (least ε) and `a_tilted_parallel_strut_refuses_its_certificate` in `sweep` | it waits: see below |
| U7 a ball's parallel | `a_zone_axis_near_a_box_row_keeps_its_radial_share` passed, which main refused | the charge refused a valid body. Its family fails the floor near a pole, so it was a re-posing (the latitude read at the circle's point) and not a deletion |
| U12 `cover`'s `holds_points` | none; only its own synthetic row read another side of the band | its family at `Interval` is owed |
| U9 `RuledCylinders`, 3 | none | the foot is still good only to a roundoff of how far off it stands |
| U12 `extent`'s `turn_lever` | the row that states the charge | a plane square to the axis needs an arm of its own |
| U8 `apart_charge` | the row that states the charge | its family at `Interval` is owed |

**U7 goes after the conics, and the order is not to be found twice.**
`charged_distance` takes a few roundings of a carrier's reach off its distance
from the chart before the distance is decided. Without it:

- *A valid sliver is refused*, at the least ε: a turned sliver whose edge reads
  2.0e-12 m off its cylinder.
- *Three rows of near-parabolic sections fail.* Their ellipses have semi-axes
  near 1e9 m, so a distance read in `f64` is good to about 1e-7 m there. Of the
  170 sections that `a_near_parabolas_focal_image_reads_its_own_miss` judges at
  the least ε, 169 read past ε, by up to 1.0e-6 m, and 98 of those certify. It
  is rounding and no miss: the rigorous floor under the true miss is at most
  1.5e-11 m beside the twelve largest readings, and the row asserts that none
  past Kε certifies.

So the distance has to be read from a conic held near its arc before the charge
can go, which is U3's ground.

## Owed, and no marked site

- `topo::validate::resolved` keeps an `ε/K` share of the band for readings
  whose chain amplifies its rounding. It goes when no such reading is left.
- `geom_brep::implicit_gradient` reads a cylinder's normal at `p` from the
  frame's stored origin `o`, so its direction is good to about `u·|p − o|/r`.
  Measured on 2026-12-11 against exact arithmetic, and not since: a wall of
  radius 1 cm read 500 m along its axis, against a plane 5e-11 rad off its
  ruling, had `sin ψ` wrong by 18%. Owed: the normal read about `p`'s foot on
  the axis, for every reader of it.
