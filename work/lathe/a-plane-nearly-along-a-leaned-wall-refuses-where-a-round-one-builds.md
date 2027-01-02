---
id: a-plane-nearly-along-a-leaned-wall-refuses-where-a-round-one-builds
kind: issue
title: At f64 a plane within a degree or so of a leaned wall's direction can refuse where a round wall's cut builds
status: open
opened: 2026-12-25
priority: P2
cost: M
refs: [a-boolean-cuts-no-elliptic-cylinder-wall]
---

Found by the review of PR 10910 (its probe is
`crates/step-import/examples/review_10910.rs` on `lathe/review-10910`, mode
`cond`). A leaned disc is cut through its middle by a plane whose normal makes
`c = |axis·normal|` with the wall, and a round post standing on the same axis
by the same plane. The round post built at all but five of 2,630 poses; the
leaned one refused, typed, in:

| lean | ε 1e-9, `c` 1e-4 to 1e-3 | ε 1.37e-12, `c` 1e-4 to 1e-3 | 1e-3 to 1e-2 | 1e-2 to 1e-1 |
|---|---|---|---|---|
| 1 : 1 | 0 of 56 | 93 of 93 | 89 of 198 | 0 of 159 |
| 10 : 1 | 3 of 54 | 83 of 93 | 119 of 168 | 10 of 177 |
| 20 : 1 | 13 of 52 | 91 of 94 | 156 of 195 | 24 of 173 |

(`c` was drawn from 3e-4 up.) At 1e-9 none refused at `c ≥ 1e-3`, and at 1e-6
one of 465. One that refuses at 1e-9: the disc
along `(-1.76047163, 19.92236782, 1)`, cut through its middle by the normal
`(0.929813076, 0.100597682, -0.354016596)`.

The counts are with the section held on its arc, as the round wall's is
(`geom_brep::elliptic_wall`, through `intersect::held_level`). Held at its far
centre, 20 : 1 at `c` about 1e-2 refused 61 of 161; the other cells stood as
they do.

## What refuses

Of 18 refusals read at 1.37e-12:

- nine are the edge's certificate, `AnalyticRung3(NoOffsetBound)`: the
  edge's first two rungs do not reach, and the third has no form for this
  kind (`implicit::conic_form_sup` answers `None`), where a round wall's has.
  **Start here.** `elliptic_wall::distance_range` holds the form already;
- five are an end's pin (`CertifyRead::EndpointEnd`), 1.6e-12 to 3.4e-12 off:
  the reading of a vertex back onto the ellipse, or the ellipse;
- four are the half at rest, its chart image read just past ε
  (`ChartIncidence::EllipticCylinder`, `EnvelopeTerm(Radius)`).

## In a Boolean (PR 10976)

A block with a side along the wall meets the same readings.

- At 1e-6, the obround along `(-3, 2, -0.65)` and a block whose side runs
  along its wall, 0.21 off the axis: `PierceCurvature` in the band, all four
  operations. It was the one pose of 154 at that ε that refused beside a twin
  that builds. It builds as its twin since 2027-01-02, when the charge for the
  wall's bend came to read the bend along the side
  (`an_obround_leaned_shallow_combines_as_its_twin`,
  `crates/sweep/tests/a_box_and_a_leaned_wall_combine_as_their_twins.rs`).
- At `Interval` and 1e-9, a side **along** the wall: the disc along
  `(0.7, -0.4, 2)` refuses all four such blocks that could be built there, and
  the obround one of the four, where the round twin builds each. What the containment and the at-rest gate
  read is enclosed 1e-7 wide. At 1e-6 all of them build. The disc and the
  obround refuse a box edge through a seam vertex there too, in all four
  operations, whose twin could not be built to compare.

## Done when

The poses of the table build where the round post's do, or each that does not
is a row here with its reason.
