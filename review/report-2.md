# PR 11690, second reading (head b45a151da6)

**Interim.** What is below is firm and will not be withdrawn without a
note here. The verdict, the mutants and the comparison with main are
still to come.

So far: 0 MAJOR, 1 MINOR, 2 NOTE.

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

### NOTE 1. `Tangent` is read far off a long spheroid
`line_spheroid_roots` answers `Tangent` for lines up to 90 ε deep at 100:1,
and refuses in band to 900 ε, since the image's depth is the lesser. Its doc
says so. The ray lane takes either as a graze and tries another ray, so this
costs rays and no answer.

### NOTE 2. Two comment lines past the width
`crates/geom/src/cover/carrier.rs:256` and
`crates/sweep/tests/an_ellipse_arc_centred_on_its_axis_revolves_to_a_spheroid.rs:489`
were not reflowed after an edit.

## The old findings, as far as they are settled

| Finding | State |
|---|---|
| MAJOR 1, a cavity out through a spheroid passes tier 3 | **Mended, by the cause.** The ray lane crosses a spheroid. Out by its pole, a cavity is refused from 11 ε on and passes to 5 ε, as the sphere's twin does (2, 5, 11, 20, 50, 100, 1000 and 1e5 ε; nine pairs of shells to 100:1 either way; ε = 1e-9). The shares .001 to 2.1 all refuse, `f64` and `Interval` |
| MAJOR 2, "on" at 12 to 90 ε off at 1:100 | **Mended** but for MINOR 1 above |
| MINOR 2, a holed face has no volume | Open, tracked (P1) |
| MINOR 4 and the other report's m1, refusals at the finest ε | Open, tracked (P3) |
| The other report's m3, `SpherePolarRate` | Mended (by reading) |
| MINOR 1, 3, 5; the other report's M1, M2, m2, m4 | Not settled yet: to be run |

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
  before the time ran out), `Interval` 10 977, boxes of 1 and 100 ε 9 353,
  `Dual64` 18 221. **No wrong side, and no "on" past 2 ε.** The refusals stand near
  edges, on the sphere as well. A whole spheroid
  over a full turn refuses none at 1e-9.
- **Sound bodies**, tier 3: 1e-9 all pass (`f64` 540, 432, 432 and 216,
  `Interval` 90, `Dual64` 135, `Sym<f64>` 27). 1e-6 all pass but 19 of the
  432 at small scales, which the first head refuses too, the same 19, in the
  profile and the revolve.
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
- **For this PR**: in that wall nearly round spheroids (c/a = 1.001 and
  0.999) answer as the sphere does at each of six radii, so nothing here is
  the spheroid's own.
