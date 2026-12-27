# PR 11690, second reading (head b45a151da6)

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 3 MINOR, 4 NOTE.

Both MAJORs of the first report and the other report's M1 are mended, by
the cause. No wrong answer was found in the new code. What is left is one
refusal that goes unsaid at a coarse ε, two bodies more refused at the
finest ε, and readings that no row holds.

## Findings

### MINOR 1. On a thin small spheroid at a coarse ε, a hole that crosses its face's rim is still found by no reading but the missing volume (DEMONSTRATED)

What is left of the first report's MAJOR 2.
`crates/topo/src/spheroid_region.rs:219` (`beside_an_edge`) and `:273`
(`image_on_an_edge`); `crates/topo/src/one_region.rs:20-31`.

- **Input.** `probe_w5_pocket pocket` at `CAD_TOLERANCE_EPS=1e-6`,
  a = 1, c = 0.01 (least radius of curvature `m²/M` = 1e-4 = 100 ε): the
  notch's top 12, 30, 60, 90 and 300 ε past the rim.
- **Got.** `VolumeUncomputable { KindUnbuilt }` alone, which the sound body
  beside it gets too. At 900 ε and beyond, `CycleOffFaceSide`. At ε = 1e-9
  and 1.37e-12, and at ratios 1, 1.0001, 10, 100 and 0.1 at 1e-6, each of
  these is `CycleOffFaceSide`.
- **Why (by reading).** `beside_an_edge` needs `4d` under the least radius
  of curvature by more than the band, and `x` past `2d²/bend` by more than
  the band, which leaves `d` between about 14 and 22 ε here. The image
  reader takes over from about `10ε·M/m`, 1000 ε. Between the two the point
  is refused, and `one_region` sets a refused vertex aside once another
  vertex of its cycle reads on the face's side, as the notch's lower ones
  do. So the finding is dropped and not reported as undecided.
- **What it costs today.** Nothing unsound passes: no spheroid face with a
  hole has a volume. It opens when that row closes.
- **What to do.** `work/ovoid/a-spheroid-face-with-a-hole-has-no-measure.md`
  says that the door's own rows hold the reading. They hold it at
  ε = 1e-9 only. Say so there, and ask its "Done when" at ε = 1e-6 as well
  (or for `m²/M` down to 100 ε).

### MINOR 2. Two sound bodies that the first head passed now refuse at the finest ε (DEMONSTRATED)

`crates/geom-brep/src/pcurve_cache.rs:16276` (`chart_distance`).

- **Input.** `probe_w5 sound_interval` at `CAD_TOLERANCE_EPS=1.37e-12`: the
  dome and the bowl of a = 100, c = 1, over a full turn, at `Interval`.
- **Got.** `Pcurve { Certify { Incidence(Undecided) } }`. The first head
  passed both, and the spheres of either radius pass.
- **Cause.** The distance from above, whose enclosure is wider than the
  residual's was. With the residual put back in that one place
  (`W5_MUT=20`) both build, and no other body of that run changes.
- The gain is real too: over all populations at that ε these two are the
  only new refusals, and 24 `f64` bodies that refused now pass. At 1e-9
  nothing sound refuses.
- **What to do.** Either tighten the enclosure, or put these two in
  `work/ovoid/a-spheroid-thirty-times-as-long-as-wide-refuses-at-the-finest-tolerance.md`,
  whose `Interval` count is now 33 of 90 and not 31.

### MINOR 3. Readings of the new code that no row holds (DEMONSTRATED)

Each was changed by a switch (`review/mut2.py`), one at a time, against the
rows named `spheroid` in `geom`, `geom-brep`, `topo` and `sweep` (less the
`Interval`, `Dual64`, `Sym`, pose and measure rows of `sweep`), and stayed
green.

| Switch | What it changes | Is it a fault? |
|---|---|---|
| 26 | `line_spheroid_roots`: a crossing in band read as a miss | **Yes**: 84 points on the wrong side in `pip_small` at 1e-6, to 40 ε off |
| 23 | `Ball::elevation` read by the bound from below | **Yes**, at a coarse ε: 11 points "on" at 11 to 20 ε off, at 1 by 0.01. `a_point_off_a_spheroid_is_not_on_its_face` names this mutant, and is green on it at the default ε. It can hold it only at 1e-6, where it is red for a fault of its own |
| 30, 33 | `beside_an_edge` without the stand-off `2d²/bend`, or without `4d` under the bend | By its proof, yes. None of my points shows it |
| 31 | `beside_an_edge` with a slit read by its side | By its proof, yes. None of my points shows it |
| 3, 4, 15 | clearance's `globe` without a spheroid, the pole slivers without one, `onto` leaving its point | Open since the first report. The bowls stay embedded without each |
| 32 | the aim not drawn back onto the spheroid | No: it costs rays |

Of the thirteen mutants that the first report listed as uncaught, ten are
now caught, each by a row that names its reading. These were caught too:
the map without its vector, the equatorial sphere for the map, the image
reader's "on" handed on, a near edge taken as alone, both readings of an
arc beside a spheroid, the floor `1/M`, both arms of `to_spheroid` and its
floor, and the three bounds of `off_spheroid`.

### NOTE 1. `Tangent` is read far off a long spheroid
`line_spheroid_roots` answers `Tangent` for lines up to 90 ε deep at 100:1,
and refuses in band to 900 ε, since the image's depth is the lesser. Its doc
says so. The ray lane takes either as a graze and tries another ray, so this
costs rays and no answer.

### NOTE 2. Two comment lines past the width
`crates/geom/src/cover/carrier.rs:256` and
`crates/sweep/tests/an_ellipse_arc_centred_on_its_axis_revolves_to_a_spheroid.rs:489`
were not reflowed after an edit.

### NOTE 3. The embedding of a thin bowl is dear
A wall of 0.01 on 1 by 10, full turn, with a pole, takes 136 s at ε = 1e-9
and 306 s at 1.37e-12, where the unit sphere's takes about 1 s. The box was
loaded, for both alike. The question is not in the gate yet, so nothing
pays this today.

### NOTE 4. A 10 by 1 bowl at the finest ε
The author's red row: wall 0.1, 1 rad, ε = 1.37e-12, refused `Uncertified`,
`Departure`. Reproduced, with a pole and bored. It is the same with the
floor `1/M` taken out of `off_spheroid`, and the unit sphere's own bowl is
refused alike at a wall of 0.001. So it is a limit of the departure arm,
which a spheroid meets at a thicker wall. Not traced further.

## The old findings, as far as they are settled

| Finding | State |
|---|---|
| MAJOR 1, a cavity out through a spheroid passes tier 3 | **Mended, by the cause.** The ray lane crosses a spheroid. Out by its pole, a cavity is refused from 11 ε on and passes to 5 ε, as the sphere's twin does (2, 5, 11, 20, 50, 100, 1000 and 1e5 ε; nine pairs of shells to 100:1 either way; at all three ε). The shares .001 to 2.1 all refuse, `f64` and `Interval` |
| MAJOR 2, "on" at 12 to 90 ε off at 1:100 | **Mended** but for MINOR 1 above |
| MINOR 2, a holed face has no volume | Open, tracked (P1) |
| MINOR 4 and the other report's m1, refusals at the finest ε | Open, tracked (P3) |
| The other report's m3, `SpherePolarRate` | Mended (by reading) |
| MINOR 1, the doc's claim of first order | Mended (by reading): it is held to depths small against `m²/M` |
| MINOR 3, two rows that could not fail | Mended: `beside_a_section_no_point_reads_the_wrong_side` goes red without `beside_an_edge`; the other now counts paths (by reading) |
| MINOR 5, thirteen uncaught mutants | Ten mended. `globe`, the pole slivers and `onto` are open (MINOR 3) |
| The other report's M1, thin bowls refused | **Mended, by the cause.** Every bowl run is embedded at ε = 1e-9: 1 by 1.5 to a wall of 0.003, 1.5 by 1 to 0.01, 1 by 10 to 0.01, 10 by 1 to 0.01, 1 by 100 and 100 by 1 at 0.3 and 0.2, a full turn and 1 rad, with a pole and bored. Not run: walls of 0.001, and 10 by 1 at 0.01 bored |
| The other report's M2, sixteen uncaught mutants | Mended as far as mine cover them (contact gradient, Hessian, crest, rolling ball, caps, channels, outset, turn, divisor, arms, normal, the azimuth's lever). The coaxial decision's lever has its two rows by reading; I did not switch it. `no_pole_slivers` is open |
| Its m2 and m4, rows that stop at 10:1 | Mended in the new rows of `geom`, `geom-brep` and `topo`, which go to 100:1 (by reading) |

## What was tried on the new code, and held

- **The two bounds** against an oracle at 50 digits (`review/judge.py`), 13
  pairs of radii from 1:1 to 100:1 both ways, 1500 points each, from 0.1 ε
  to the centre, at the poles, the equator and between, at ε = 1e-9 and
  1e-6. `off_spheroid` was never past the distance and `to_spheroid` never
  under it, past rounding (7e-15 m, nearly round). To half the least radius
  of curvature `to_spheroid` is at most 1.026 of the distance, inside the
  thirtieth that its doc states. Over boxes both held at each point tried.
- **The line's crossing** against the same oracle, 2400 lines a pair,
  through poles, along the axis, through the centre, tangent, and grazing to
  25 ε either side: no crossing read as a miss, no miss as a crossing, and
  every `Interval` root holds the true one.
- **Points placed in bodies**, against the profile's own distance: `f64`
  94 515, turned at 1.37e-12 44 174, `f64` at 1e-6 41 569 (ratios to 30:1
  before the time ran out) and 24 215 with least radii of curvature from
  20 ε, `Interval` 10 977, boxes of 1 and 100 ε 9 353,
  `Dual64` 18 221. **No wrong side, and no "on" past 2 ε.** The refusals stand near
  edges, on the sphere as well. A whole spheroid
  over a full turn refuses none at 1e-9.
- **Sound bodies**, tier 3: 1e-9 all pass (`f64` 540, 432, 432 and 216,
  `Interval` 90, `Dual64` 135, `Sym<f64>` 27). 1e-6 all pass but 19 of the
  432 at small scales, which the first head refuses too, the same 19, in the
  profile and the revolve. At 1.37e-12: `f64` 454 of 540, 392 of 432, 324
  of 432 and 132 of 216 (the first head: 444, 383, 322 and 129), `Dual64`
  93 of 135 as before, `Interval` 57 of 90 (59 before, MINOR 2).
- **Other kinds**: 2858 answers about bodies with no spheroid (tier 3, the
  embedding, measure, wedges, flipped and moved faces, points) are the same
  text on main's parent of the merge (1a644d597c) and on this head. So the
  sphere's path through `ball_roots` moved nothing that is read there.
- **Unsound bodies**: 8736 edges off the surface at 1e-9 and 1260 flipped
  faces at 1e-9 and at 1e-6: none passes.

## Main, and not this PR: a cavity out through its outer wall passes every check that a user's body passes

Asked for by the coordinator. **It passes, to 1 mm out, on a sphere in a
cylinder. It is ruled, marked *Not yet* and tracked, so there is nothing
new to file.**

- **Body.** A cylinder of radius 1 m and height 4 m with a sphere's cavity
  about its centre, whose stored radius is grown past the wall. The poles
  stay well inside.
  `probe_w5_2 cavity_through_a_wall_at_every_door`, `f64`, ε = 1e-9 m. The
  crossing is made by restating stored numbers, since the profile door
  refuses to draw it. That an import can carry one is by reading only.
- **Depths tried**: 0, 2, 12, 100, 1e3, 1e4, 1e5 and 1e6 ε, which is to
  1e-3 m. At each of them `validate`, `validate_closed`,
  `validate_geometric` (tier 3) and the finish pass, and `topo::subtract`
  takes the finished body, cuts a slab off its top and finishes the result.
- **From 2e-3 m to 0.1 m** (2e6 to 1e8 ε) tier 3 says `NegativeVolume` and
  the finish refuses. That is luck of the ray that reads the solid's sign,
  which there meets the cavity first, and no reading of the crossing. With a
  spheroid's cavity half as high as wide the same body passes to 0.13 m.
- **One check does see it**: `validate_pseudomanifold` (tier 3′), given no
  contact records, refuses at each depth (`UnrecordedContact`, an edge
  crossing an edge; in band at 2 ε). The finish does not refuse on it. Here
  both walls' seams stand at one azimuth. Seams turned apart were not run.
- **Where it stands.** `docs/DESIGN.md` `[topology.tiers]`: "Each solid's
  boundary is embedded off its ties", asked by the embedding question inside
  the gate, "*Not yet:* the gate does not ask it". The row is
  `work/embedgate/the-at-rest-gate-certifies-embedding.md`, P0. In the code
  `shell_winding_errors` (`crates/topo/src/validate.rs`) says that "no check
  before this one establishes that shells do not cross". The row does not
  have this body or its depth, which may be worth adding as a measurement.
- **The embedding question answers it**, asked by hand of the finished
  body: `Crosses` at 1e-4 m out.
- **For this PR**: in that wall nearly round spheroids (c/a = 1.001 and
  0.999) answer as the sphere does at each of six radii, so nothing here is
  the spheroid's own.

## Read, and nothing found

The merge c67721ca63's conflicts are settled as each side meant
(`aim_narrows` keeps both kinds, the restating support is gone, the fixtures
are the revolve's). `beside_an_edge`'s argument holds as I read it: a foot
at a vertex has a neighbour within `2d`, so the edge is not alone. The
coaxial lever: a section turned off the axis stands `a·θ` off at its
farthest, long and flat, so the equatorial radius is the exact one.

## Style

Questions exercised: Q1, Q3, Q4, Q5, Q7. Not exercised in earnest: Q2, Q6, Q8.

- (Q1, sure) `a/c` is spelled as its own quotient in seven places and
  `c/a` in two more: `pcurve_cache.rs:9162`,
  `pcurve_cache/projected.rs:3262` and `:3782`,
  `curve_face/composite/walk.rs:973`, `contact.rs:2708`,
  `ssi/residual.rs:425` and `:470`. `m²/M` got its one name in this pass
  (`least_curvature_radius`); this one did not.
- (Q3, sure) `a_point_off_a_spheroid_is_not_on_its_face` names a mutant that
  it holds at a coarse ε only (MINOR 3).
- (Q4, sure) The P1 row says that the door's rows hold the reading (MINOR 1).
- (Q5, likely) `SpheroidFaceRegion::image_on_an_edge` promises a refusal "in
  the band", and one of its readers, `one_region`, drops it unsaid.
- (Q7, unsure) `PoledChart::of` and `equatorial_arm` hold their kinds by a
  panic in the fallback arm.

## What ran, and what did not

- All probes ran in debug builds, on a box shared with other lanes. The
  container was restarted once. The runs that it cut were run again.
- **Cut short**: the 8736-edge population at ε = 1e-6 did not end in 20
  minutes, and at 1.37e-12 it was not run. The slow rows of `sweep`
  (`Interval`, `Dual64`, `Sym`, any pose, closed forms) were not run against
  the mutants.
- **Not run**: `Sym<f64>` at 1.37e-12, `Sym<Interval>` anywhere, the gates,
  clippy, `mesh`'s and `step-export`'s rows, a body imported from STEP with a
  cavity out through its wall.
