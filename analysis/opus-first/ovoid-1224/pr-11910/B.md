# Review of PR 11910 (reviewer rB)

Head reviewed: `b4be91e4492024c0614c8ee987cee8703f78065f`. The change
read: `git diff 89de688f4ba0..b4be91e4492`. The PR's body was read again
before this was written and had not changed since the review began.

## Verdict

**APPROVE-WITH-FIXES.** No wrong body, no wrong reading and no panic
turned up in 3,670 booleans and 98,658 reads of my own. What needs
fixing is in the tests and the reporting: two refusals that the body and a
row's doc say do not happen, a row that is vacuous at a third of its
ratios, and mutants of the new arms that no row catches.

Counts: **0 MAJOR, 8 MINOR, 9 NOTE**, and 24 style findings.

## MAJOR

None.

## MINOR

**m1. A needle refuses a window of slight leans, which the row's doc and
the body say build. DEMONSTRATED.**
`crates/sweep/tests/a_spheroid_is_cut_aslant_by_a_plane_face.rs:231-232`
("builds at every ratio, however slight its slope is past the band");
the row asks tilts 0.5, 1.2 and 1e-2 only (`:240`). Input: the row's own
half-space (the brick `y ≥ 0` turned about the row's axis, raised
`level·c`), radii 1:100, every level and every operation. Refused as
`Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted, error:
AnalyticRung3(KernelLimit { operand: Spheroid, bound: 4.5e-9, .. }) })))`
at:

| radii (a, c) | tilts refused | tilts beside them that build |
|---|---|---|
| (0.001, 0.1) | 3e-4 (12 of 16), 1e-3 (16 of 16) | 1e-4, 3e-3 |
| (0.01, 1) | 1e-4 (12 of 16), 3e-4 (16 of 16) | 3e-5, 1e-3 |
| (0.1, 10) | 3e-5 (12 of 16), 1e-4 (16 of 16) | 1e-5, 3e-4 |
| (1, 100) | 1e-5 (12 of 16), 3e-5 (16 of 16) | 3e-6, 3e-4 |

Leans slighter than the window build (down to 1e-9 rad), and so do
steeper ones. The window moves with the size as `tilt²·a` held, so it is
not one ε of lean. The refusal is typed, and the margin it quotes is
inside the band, but it is a kernel limit and not a tolerance verdict,
and it is in neither "What is still refused" nor a row under `work/`
that I could find by its wording. Nothing was found at the milder ratios
or on the discs at the tilts I asked (3e-6 to 1e-3).

**m2. A disc refuses a plane within about a thousandth of a radian of
holding its axis, as an invalid result. DEMONSTRATED.**
Same half-space, oblate bodies. At tilt 1.5707 (9.6e-5 rad from holding
the axis): (1, 0.01), (10, 0.1), (0.1, 0.001), (100, 1) refuse every
level and operation; (1, 0.1) refuses at level 0.9 only. At tilt 1.57
(8e-4 rad): the 100:1 discs refuse at level 0.9. Tilt 1.565 and less
builds everywhere. The refusal is `ResultInvalid { findings: NotFinished
{ findings: [Pcurve { finding: Certify { error: NoGeneralLane { chart:
Spheroid, carrier: Ellipse, gap: Pose { piece: 45, channel: Azimuth } }
} }] } }`: the boolean builds the body and the result's gate then has no
pcurve for the rim. The body files "a cut parallel to the axis"; this is
a cut that is not parallel, by far more than the band, and the prolate
bodies and the mild oblate ones build it. Typed, but found at the
result's gate and not where the section is read, and not reported.

**m3. `a_cut_spheroid_is_cut_again_across_its_rim` does not cross the rim
at two of its six ratios. DEMONSTRATED** (by an oracle that runs no
kernel code, `rB_does_the_prs_second_cut_cross_the_rim`).
`crates/sweep/tests/a_spheroid_is_cut_aslant_by_a_plane_face.rs:257-291`.
At (1, 0.01) and (100, 1) the brick `[(-2, -0.5), Y, Z]` meets the body
wholly on one side of the first plane: of its 0.18746 of the unit ball,
0.18746 is in the half-space and 0 outside. So the second cut meets no
rim there, `share` returns `0.0` for the empty result through `map_or`
(`:273`), and the row's sum holds with one term. At the other four
ratios it does cross. The row also asserts only the sum of the two
shares (`:284-287`), so a volume moved from one side of the first cut to
the other passes. The row's closing note in the work row ("a second cut
across an earlier rim among them", for "radii to a hundred to one either
way") rests on this. My own second and third cuts do cross at all six
ratios and are right (claim 1).

**m4. Nine of my thirteen mutants turn no row red. DEMONSTRATED** (the
table is under claim 11).
Six are in topo, each run against topo's library rows named `spheroid`,
`sectors::`, `vertex_section`, `sector_face` (136 rows) and against
sweep's `a_spheroid_is_cut_aslant_by_a_plane_face`,
`a_spheroid_is_cut_by_a_plane_face` and
`a_spheroid_face_is_read_at_rest_as_its_spheres` (22 rows, the slow ones
included):

- `crates/topo/src/boolean/sectors.rs:428` — the spheroid arm of
  `section_span` returning `None`;
- `crates/topo/src/vertex_section.rs:413` — `read_kind` answering `false`
  for a spheroid;
- `crates/topo/src/chord_join.rs:4818-4829` — the image's miss not asked
  before a ring's loop arc is taken;
- `crates/topo/src/ring_path.rs:285` — the chart normal read on the body's
  offset;
- `crates/topo/src/chord_join.rs:2239` and `:2240` — a parallel section
  not marked square, and an aslant one marked square.

The first two are arms that the work row lists as done ("the sector's
span", "the plane's trace at a vertex"), and the third is the join's own
copy of a decision that the body says a mutant of was caught. Three are in
geom-brep and survive its rows, topo's and sweep's:
`crates/geom-brep/src/pcurve_cache/speed.rs:447` (the latitude's lever
not divided by `max(k, 1)`),
`crates/geom-brep/src/curve_face/pose.rs:2839` (the noise not divided by
the floor) and `crates/geom-brep/src/implicit.rs:934` (`per` taken as
`2a`). Some of the nine may be equivalent: three of my probes gave the
same outcomes under five of them. Then the code they remove is not needed
by anything that is asked, which is the same finding from the other side.

**m5. The touch row passes on any refusal, and does not exclude "on".
BY-INSPECTION.**
`crates/geom-brep/tests/a_conic_crosses_a_spheroid.rs:198-204` accepts
`Read::Touch | Read::Refused` for a circle within ε, so a reader that
refuses every touch passes; `:205-212` asks only "not Touch, and no
crossing" at 1.2 ε and 0.8 Kε, which `Read::On` and `Read::Refused`
both meet. The body says the floor's mutant is not caught here and is
caught in topo; this is the same weakness, wider.

**m6. The oblique row asks two of the four operations that the body
names. BY-INSPECTION.**
`crates/sweep/tests/a_spheroid_is_cut_aslant_by_a_plane_face.rs:236-251`
asks `subtract` and `intersect` of the spheroid and the half-space, and
`subtract` moved. The work row's "∪, both ∖ and ∩ ... and an oblique
half-space" is not asked for ∪ or for the half-space less the spheroid.
I ran both: they are right wherever the other two build.

**m7. New code charges rounding by hand, under the debt marker it copies.
BY-INSPECTION** (claim 9).
`crates/geom-brep/src/implicit.rs:935` (`// bare-rounding: re-pose — a
hand charge of rounding, owed a re-posing.`) in the new
`conic_spheroid_form`, and the spheroid arm of `conic_quadric_noise` in
`crates/geom-brep/src/curve_face/pose.rs:2839`, whose rounding is divided
by the floor. DESIGN `[simple.conditioned]` has nothing charge float
rounding. The marker is honest, and fifteen others stand in the file,
but this is a new instance and the body's "nothing charges rounding" does
not say so.

**m8. No certified measure is asked over a box, and none exists at a
`Dual`. DEMONSTRATED** (claim 8).
`crates/sweep/tests/a_spheroid_is_cut_aslant_by_a_plane_face.rs:294-314`
builds over point boxes and measures nothing. Over boxes of width 1e-12
in the plane's height or lean my probe got the truth inside the
certified bounds in 40 of 48 cases and a typed refusal in 8. At
`Dual64` the cut builds and `topo::mass_properties_structural` refuses
`Face { source: KindUnbuilt { kind: Spheroid } }`, which is PR 11774's
and not this change's, so the volume's derivative by the plane's height
and lean cannot be asked at all.

## NOTE

**n1.** A brick over, on or beside a pole of (1, 0.01) is refused in the
band (`Escalated(AskedReading { decision: PierceCurvature, .. margin
8.5e-9 })`, `CurvedSectorSideUnsupported { verdict: Zero(.. 3.2e-10) }`),
12 of 144 cases; the same shape at (100, 1) builds. Typed and in band.
DEMONSTRATED.

**n2.** Every boolean of a cut body with the whole spheroid again, or
with another cut body of it, moved or not (17 per ratio), is refused
`CurvedPierceUnsupported`. This is the filed curved partner, and it is
why "no boolean reaches" a conic against a spheroid: I found none that
does. DEMONSTRATED.

**n3.** `crates/topo/src/spheroid_region.rs:310-316`: an image decided
not round is refused as `RegionRefusal::RayExhausted`, which says that
rays ran out. BY-INSPECTION.

**n4.** `crates/topo/src/ring_path.rs:285`: `chart_normal`'s spheroid arm
gives the image's radial direction taken back through the map, which is
not the spheroid's normal (that is along `M²q`). `lean` never reaches it
(`ring_path.rs:921` recurses onto the image first). Reading the
body's own offset there turned no row red (claim 11, mutant 10).
BY-INSPECTION.

**n5.** `crates/geom-brep/src/implicit.rs:862-875`: `ConicForm`'s docs
still say `per` is "`2r` on a sphere or a wall" and `floor` is "`1` on a
sphere or a wall", with no spheroid, and "`|F| ≤ |res|` everywhere" is
true to first order only: outside, `F = (|Mq|² − m²)/2m` is the image's
distance times `1 + d/2m`. The sphere's has the same slack. BY-INSPECTION.

**n6.** `crates/geom-brep/src/props/curved/spheroid.rs:331`:
`if let Ok(iso) = self.edge(e, band)` drops `Escalated` and `OffSurface`
alike and falls to the general reading. I judge it sound (the general
reading bounds the miss from above), and 2,100 loops with an edge moved
off never read a side past Kε. BY-INSPECTION, with the probe.

**n7.** The work row asks that
`an_edge_aslant_on_a_spheroid_is_refused_as_unbuilt` "turns into a row
that builds". It was deleted, and a lens case added to another row.
Spec deviation, unreported, harmless.

**n8.** `crates/sweep/tests/a_spheroid_is_cut_aslant_by_a_plane_face.rs:25-40`:
`radii()` drops ratios by the run's ε, so the same row name covers six
shapes at 1e-9, two at 1e-6 and four at 1.37e-12.
The body's reasons are true where I asked (claim 9), but the filter drops
more than they cover: at 1e-6 the oblique half-space is right at the four
far ratios in 126 of 128 cases, and at 1.37e-12 what I asked of (1, 100)
is right in 44 of 48. DEMONSTRATED.

**n9.** The body's "10 mutants, run before the last merges" were not run
again at the head that is offered. I did not run them.
Four of mine that are of their kinds (1, 2, 5, 15) are caught at the head.

## The claims

Every volume below is against a closed form (a cap of the unit ball,
taken through the stretch) or against my own midpoint quadrature of the
unit ball inside the half-spaces, whose error is printed beside each case
and is the bar a case is held to. "Right" means inside that bar and inside
the kernel's own certified bounds, at rest.

**1. No wrong body: held.** 0 wrong, 0 not at rest, 0 unmeasured, 0
kernel panics in 3,094 booleans at ε 1e-9, `f64`:

- the PR's oblique half-space at 13 leans from 1e-9 to 1.5707 rad, 4
  levels, 6 ratios, all four operations (∪, ∩, both ∖): 1,196 right, 52
  refused (m1, m2); and three finer sweeps of the lean (1,072 more: 896
  right, 176 refused, all m1 or m2);
- a second and a third cut, each across the rims before it, both sides of
  each: 36 of 36 right, at all six ratios;
- a brick's corner, and its edge, 1, 2, 5 and 20 ε inside and outside the
  wall and on it: 132 right, 300 refused, every refusal typed;
- bricks over a pole, with a pole on a face, beside a pole, and turned
  about a skew axis: 132 right, 12 refused (n1);
- the body moved 100 from the origin and turned: 36 of 36 right. At 1e4
  and 1e6 the session's box does not hold the body, so nothing was asked;
- a cut body against the whole spheroid or another cut of it: 24 single
  cuts right, 102 recombinations refused (n2);
- at ε 1e-6 and 1.37e-12, the oblique half-space (384 cases) and the
  corner and edge at 20 ε (192): 0 wrong (claim 9).

Not asked: a brick through the whole wall beyond the PR's own rows (which
pass), and refused cuts that build after a nudge beyond the sweeps above.

**2. The rim's envelope bounds the stray, in the body's metres: held.**
30,672 poses (8 ratios to 100:1 and 1:100, frames tilted and not, exact
sections and sections moved, grown or tilted by 0.2 to 3,000 ε, whole
turns and short spans): 7,921 certified, and in none did the sampled
miss (2,000 samples, my own point-to-spheroid distance) pass the envelope.
The nearest was a miss of 0.9999989 of its envelope, on (1, 0.01). None
that certified stood more than Kε off.

**3. "On" for a conic: held.** 14,720 reads: 2,135 read on; the farthest
of them stands 0.986 ε off, none past 2 ε, none past Kε. Every exact
section (640) read on: none refused, none read off. Two spans of 1e-3 rad
that stand 0.19 ε and 0.14 ε off, on carriers moved 12 ε, were read
`Isolated` with no root. That is the reader's stated contract for a run
with no root on it (`crates/geom-brep/src/curve_face/pose.rs:132-141`) and
not this change's; I did not ask the sphere's door the same pose. The
floor's direction (`m/max(a, c)`, so "on" is asked of `F/floor`) is right
by hand. This probe was cut from 58,880 reads to 14,720 because my oracle
was slow.

**4. Where a conic crosses, touches or misses: held, for crossings.**
51,166 reads of circles and ellipses against spheroids to 100:1, whole
and in spans: 38,970 answered (14,038 with none, 18,230 with one, 6,284
with two, 6 with three, 412 with four), 12,196 refused, 0 wrong: the
number and the places agree with the sign changes of my distance, a
crossing within the band of a span's end excepted. Touches were not
asked beyond the PR's own row (m5). **Does a boolean reach the shallow
crossing placed by its chord? Not that I could make**: every boolean
that puts a conic edge against a spheroid face of another body was
refused `CurvedPierceUnsupported` before it (n2).

**5. The least radius beside a vertex: held, as stated.** By my own
sampling of both principal radii along the meridian, for 25 radius pairs
from 1:1.01 to 1:1000 and 1000:1, the least radius within 0.56 of
`spheroid_radius_beside` of any point is no less than it (worst ratio
`1 − 4e-16`). Whether `PierceLever::of` reads no further than that was
read, and not run (s24).

**6. A loop's side with an aslant edge; an edge that misses: held.**
2,100 loops with an edge moved off the spheroid by 0 to 3,000 ε: no side
was read for an edge more than Kε off, and no exact loop was refused. The
ring's paths on the image sphere were exercised only through the booleans
of claim 1 (the slab rows of the PR pass); no probe of mine put a path in
band of a hole's edge on the image and off it on the body.

**7. Every refusal typed, none panics: held.** 642 refusals in claim 1's
runs at 1e-9 and 110 at the other two ε, each a typed `BooleanError`. The only panics were my probes' own
`finished` assertions on operands. Two refusals are true but arrive in a
form that says less than it could: m2's `ResultInvalid`, and m1's
`KernelLimit` for what is a reading in the band.

**8. Boxes and `Dual`: partly held, partly not settled** (m8). Point
boxes and boxes of width 1e-12 in the height or the lean: 40 of 48 hold
the truth inside the certified bounds, 8 refuse typed. Boxes of 1e-9 and
wider: my half-space operand itself does not finish over them, so nothing
was learned. `Dual64`: 24 of 24 cuts build and none can be measured.

**9. Nothing charges rounding; the reasons for the ratios left out:
broken in one place, the reasons true.** m7 is a hand charge of rounding
in new code. The reasons hold as far as I asked: at 1e-6 every brick
corner or edge 20 ε from the wall of a 100:1 or 1:100 body is refused in
the band (64 of 64, `PierceCurvature` or the sector's side at a margin
inside the band), and at 1.37e-12 the half-space on (100, 1) is refused
in 12 of 32 cases by `AzimuthPeriod` at margins of 1e-12 to 4e-12, which
is rounding at a coordinate of 100. But `radii()` leaves out more than
the reasons cover (n8).

**10. No other kind's answer moved: held by reading, and by a part of
the suites.** Every shared function in the diff is the identity for the
other kinds; two messages changed wording
(`crates/geom-brep/src/pcurve_cache/projected.rs`, the reflected-image
refusal; `crates/topo/src/meeting.rs:28`, `:98`). Run at the head: 179
geom-brep library rows named for conics, spheroids, ring paths and
sections, 80 of geom-brep's integration rows, 300 of topo's library rows
of the same names, all green. The whole fast sets were not run.

**11. The tests can go red: partly.** Thirteen mutants of my own, each
switched by an environment variable in one build
(`review/rB-mutants.patch`; the committed tree does not carry them):

| # | mutant | result |
|---|---|---|
| 1 | `spheroid_lipschitz` returns 1 | caught: `spheroid_lane_rows::the_envelope_covers_an_image_whose_data_are_off` |
| 2 | the stored stretch's drift term dropped | caught: the same row |
| 3 | `Lever::Latitude` not divided by `max(k, 1)` | survived geom-brep's library and integration rows and sweep's; my envelope probe's 30,672 outcomes did not change under it either |
| 4 | the spheroid's noise not divided by the floor | survived geom-brep's, topo's and sweep's rows |
| 5 | `culled` reads the offset on the body | caught: both rows of `a_conic_crosses_a_spheroid` |
| 12 | `conic_spheroid_form`'s `per` taken as `2a` | survived all four suites; my crossings probe's 51,166 outcomes did not change under it. It may be equivalent for crossings; for "on" against an oblate body it should not be, and that was not run |
| 15 | `spheroid_radius_beside`'s rate without `c/a` | caught: `curvature_arm::tests::a_spheroids_radius_beside_a_point_bounds_the_ones_near_it` |
| 7 | `section_span`'s spheroid arm returns `None` | survived topo's and sweep's rows |
| 8 | `vertex_section::read_kind` false for a spheroid | survived |
| 9 | a parallel section not marked square | survived |
| 19 | an aslant section marked square | survived |
| 10 | `ring_path`'s `chart_normal` on the body's offset | survived |
| 16 | `quadric_loop_arc` skips the image's miss | survived |

Mutants 7, 8 and 16 also left my corner-and-edge probe's 47 outcomes
unchanged (two mild ratios, the corner and the edge on the wall and 5 ε
either side), so those arms were not reached by it either: I do not know a
pose that needs them.

## Spec deviations

Reported by the author: the tangent plane, the cut parallel to the axis,
nicks at an edge, the curved partner, the chord-alone placement, the
ratios left out at 1e-6 and 1.37e-12, the slow set not run whole.

Not reported: m1, m2 (two refusals inside "builds at every ratio"); m3
(the second cut at two ratios); m6 (∪ and the reverse ∖ of the oblique
half-space not asked); n7 (the refused row deleted, not turned).

## Rubric

- **Idiom and structure: 3.** The readers are each sound where I pushed
  them, but the spheroid has four conventions for its sphere and three
  copies of "is the image round" (s1, s2), in files that were already
  very long (s22).
- **Test quality: 2.** The geom-brep rows are good: they caught four of
  my seven mutants there, and the envelope's row is tight. The sweep rows
  carry the claim "builds at every ratio and lean" and are where it is
  weakest: a vacuous third of one row (m3), ratios dropped by ε (s10), a
  least tilt of 1e-2 (m1), and six topo mutants that no row sees (m4).
- **Honesty of docs and comments: 3.** The body is candid about what is
  refused and what was not run, and the debt marker is kept (m7). Against
  that, a row's doc claims every slight slope (m1), the closing note
  claims the second cut at every ratio (m3), and three docs describe the
  code as it was before (s6, s8, s9).

## Style

Questions exercised: **Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8**. Q1's two
sweeps were run over the diff (`verbatim|re-derived|ported from|mirror
of`, and Q2's pattern): one hit, s3 below. The ones that matter most are
marked **(★)**.

**s1 (★). Four spellings of "the spheroid as a sphere". Q1. `sure`.**
`crates/geom-brep/src/conic_distance.rs:199` and
`crates/topo/src/ring_path.rs:251` use `geom::ToSphere` (the sphere of the
lesser radius); `crates/geom-brep/src/props/curved/spheroid.rs:84-95`
(`Stretch`) uses the sphere of radius `a`;
`crates/geom-brep/src/pcurve_cache/projected.rs:5305`
(`ProjectedChart::Spheroid { unstretch }`) carries the ratio alone; and
`projected.rs:3629` (`Meters::Spheroid { equatorial, polar }`) carries the
two radii again. Each converts a length between the image and the body
with its own factor, and the work row's "Traps" has to tell the reader
which sphere each reader is on. The class is a map with no single home;
the next reader on a spheroid will pick one of the four or add a fifth.

**s2 (★). The image circle of a conic is built twice, and "is the image
round" is decided in three places. Q1. `likely`.**
`crates/topo/src/spheroid_region.rs:49` (`conic_image`, with
`ConicImage::miss`) and `crates/geom-brep/src/props/curved/spheroid.rs:175`
(`Stretch::edge`) each turn an edge into its circle on a sphere. The miss
is then decided by `SphereRegionRead::ImageRound`
(`crates/topo/src/sphere_region.rs:216`, asked at
`spheroid_region.rs:310`), by `RingPathRead::ImageRound`
(`crates/topo/src/ring_path.rs:168`, asked at
`crates/topo/src/chord_join.rs:4818-4829`), and inside `Stretch::side`
(`spheroid.rs:323`). Two predicates share one name across two enums. The
copy in `chord_join.rs` has no row: skipping its decision turned nothing
red (m4's list, mutant 16).

**s3. "As in [`run_loop_arcs`]" marks a second copy that already
differs. Q1, Q2. `likely`.**
`crates/topo/src/chord_join.rs:5129` against `:4867-4868`. Both say that a
spline has no image on a spheroid. The first matches `Curve3::Nurbs(_)`
alone and the second `Nurbs(_) | Periodic(_)`, so a periodic spline edge
on a spheroid takes the conic arm in one and the refusal in the other.
I could not build such an edge, so I do not know that it matters.

**s4. An invariant held by a comment. Q2. `likely`.**
`crates/geom-brep/src/pcurve_cache/speed.rs:367`: "No line is imaged on a
chart that scales its heights." Nothing in `line_levers` (`:898`) or its
caller refuses a line on such a chart; the sentence is the guard. The
class: each new chart that scales something adds a sentence like it to a
lever that does not know the chart.

**s5. Code for a carrier that the lane refuses. Q5, Q7. `unsure`.**
`crates/geom-brep/src/pcurve_cache/speed.rs:407` (`heights_scaled`),
`:596` (`part_stretches`), `:609`. The net carrier's levers are taught
the scaled heights, but a spline on a spheroid has no lane, so the arm is
reached only through the test door. It may be there for the next unit;
nothing says so.

**s6. The module's opening premise is no longer the whole truth. Q5.
`likely`.**
`crates/topo/src/spheroid_region.rs:4-9`: "A boundary edge is a plane's
section of the spheroid, so its image is ... a circle". This change adds
`ConicImage::miss` and `images_are_the_edges` because an edge may be a
section only to within the band. The header still argues from the exact
case.

**s7. A refusal reused for what it does not say. Q5, Q7. `sure`.**
`crates/topo/src/spheroid_region.rs:314`: an image decided not round
returns `RegionRefusal::RayExhausted` (n3). A caller that reads the
refusal's name is told about rays.

**s8. A doc that describes a wrong normal as the normal, on an arm
production does not reach. Q5. `likely`.**
`crates/topo/src/ring_path.rs:275-285` (n4): "a spheroid's as its image's
radial comes back". Read on its merits the arm is not the chart normal.
`lean` (`:921`) goes to the image before `outward` is asked, so the arm
serves the two test helpers at `:3335` and `:4536` only. The class: an
arm added to keep a `match` total, with a plausible body.

**s9. `ConicForm`'s docs were not taken along. Q5, Q4. `sure`.**
`crates/geom-brep/src/implicit.rs:862-875` (n5). `per` and `floor` are
documented for a sphere, a wall and a cone; the spheroid's `per = 2a²/m`
and `floor = m/max(a, c)` are stated only at the constructor (`:918-928`).

**s10 (★). A row named "at every ratio" whose ratios depend on the
run's ε. Q3. `sure`.**
`crates/sweep/tests/a_spheroid_is_cut_aslant_by_a_plane_face.rs:25-40`.
`radii()` filters by `tol().eps()`, so at 1e-6 the rows named
`..._at_every_ratio` ask two mild ratios, and at 1.37e-12 four. The row
passes at each ε by asking less. The body does say this; the row's name
and a green CI matrix do not. The class: a premise that leaves out the
failing case, chosen at run time.

**s11 (★). `map_or(0.0, ..)` turns "the cut met nothing" into a term of
a sum. Q3. `sure`.**
`crates/sweep/tests/a_spheroid_is_cut_aslant_by_a_plane_face.rs:273`
(m3). An empty result is the case in which the row's claim (the second
cut crosses the rim) is false, and it is the case that passes most
easily.

**s12. An assertion that a refusal always meets. Q3. `sure`.**
`crates/geom-brep/tests/a_conic_crosses_a_spheroid.rs:201` and `:207-211`
(m5). Look also at the other new rows for `| Refused` in a `matches!`.

**s13. Tightness is asserted over the best case of all ratios. Q3.
`likely`.**
`crates/geom-brep/src/pcurve_cache/spheroid_lane_rows.rs:170`
(`tightest < 1.2`), `:282` (`< 3.0`), `:310-313` (`reached > 0.05`).
Each takes the best over every radius pair and cut, so a bound slackened
where the body is long passes while one mild pair stays tight. The lever
read without its division by `max(k, 1)`
(`crates/geom-brep/src/pcurve_cache/speed.rs:447`) turned nothing red in
geom-brep's rows; that mutant only slackens, but the row at `:285-289`
names it ("the latitude's lever read with its heights unscaled").

**s14. A test-side allowance for rounding. Q3, Q2. `unsure`.**
`crates/geom-brep/src/pcurve_cache/spheroid_lane_rows.rs:231-234`:
`envelope >= sup - slack`, `slack = 64·EPSILON·max(a, c, 1)`. The row
states that the envelope may fall under the sampled miss by rounding. In
30,672 poses of mine it never did, the nearest being a ratio of
0.9999989.

**s15. The interval row measures nothing, and asks one shape where it is
hardest. Q3. `sure`.**
`crates/sweep/tests/a_spheroid_is_cut_aslant_by_a_plane_face.rs:294-314`
(m8): `asked = if tol().eps() > 1e-10 { 6 } else { 1 }`, point boxes, and
`let _at_rest = finished(..)`. Its doc gives the reason for the one
shape; nothing would go red if a box's bounds were wrong.

**s16. The oblique row's stated mutant is far from what it asks. Q3.
`unsure`.**
`crates/sweep/tests/a_spheroid_is_cut_aslant_by_a_plane_face.rs:231-240`:
"Mutant: an aslant section read as the parallel beside it", with a least
tilt of 1e-2. A section read as its parallel at 1e-5 rad would not be
seen by this row, and that is where m1 lives.

**s17. A marker comment stands in for the re-posing. Q2, Q6. `sure`.**
`crates/geom-brep/src/implicit.rs:935` (m7). The debt marker is copied
with the code it marks, so the register of them grows by copying. I
found no row under `work/` named by the new instance.

**s18. Disclosed and not scheduled. Q6. `likely`.**
The body's "The slow set was not run whole" and "10 mutants, run before
the last merges" are disclosures with no follow-up named. The
chord-alone placement does have its row.

**s19. A bare `bool` for "square". Q7. `unsure`.**
`crates/topo/src/chord_join.rs:2227-2240`: `conic(c, true)` and
`conic(c, false)`. Flipping either turned nothing red (m4). A reader
cannot tell at the call what the flag buys.

**s20. `if let Ok(..)` that drops two different errors. Q7, Q2.
`likely`.**
`crates/geom-brep/src/props/curved/spheroid.rs:331` (n6). `Escalated`
(the kernel could not tell) and `OffSurface` (the edge is not there) take
one path. It reads as sound here; the class is an error swallowed because
the fallback happens to cover it.

**s21. Lists of kinds written out in messages and docs. Q1. `likely`.**
`crates/topo/src/chord_join.rs:4950`, `:5073`, `:5155`, `:5857` each gained
"a spheroid" by hand, as did `crates/topo/src/meeting.rs:28` and `:98`.
The next kind edits the same six sentences, and one will be missed.

**s22. Three files that each took "one more arm". Q8. `sure`.**
`crates/topo/src/chord_join.rs` is past 9,000 lines,
`crates/geom-brep/src/pcurve_cache/projected.rs` past 5,300 and
`crates/geom-brep/src/curve_face/pose.rs` near 3,000. The spheroid's arms
are spread through all three and through `ring_path.rs`, so no one file
shows what a spheroid is to the boolean.

**s23. The refused row was deleted and its case moved. Q4. `likely`.**
`crates/sweep/tests/a_spheroid_face_is_read_at_rest_as_its_spheres.rs`
lost `an_edge_aslant_on_a_spheroid_is_refused_as_unbuilt` (n7). I looked
for prose that still cites the removed refusal (`aslant` beside `refus`,
`unbuilt`, `unprojected`, `UnsupportedChart` in `crates/*/src` and the
READMEs) and found none: that half of Q4 came back empty.

**s24. Constants argued in a comment, checked by one row. Q2, Q6.
`unsure`.**
`crates/geom-brep/src/curvature_arm.rs:135` (`8w³/27ac`, `0.56`). The row
`a_spheroids_radius_beside_a_point_bounds_the_ones_near_it` does go red
when the rate loses its `c/a`, and my own sampling over 25 radius pairs
agrees with the bound. What no row holds is the caller's side of it:
that `PierceLever::of` (`crates/topo/src/boolean/sectors.rs:1303`) reads
no further than `0.56` of the radius it is given.

## What I executed, and what I did not

**Built**, in a target directory of this worktree alone, with debug info
off: the test binaries of `sweep`, `geom-brep` and `topo` at the head,
with my probes and the mutant switches in (`RB_MUT` unset is the head's
own behaviour; every baseline below was taken that way).

**Ran, at the head:**

- my probes, each alone, by its test binary:
  `crates/sweep/tests/review_rB_probes.rs` (eight tests; they print and
  assert nothing, and the lines were read and counted),
  `crates/geom-brep/tests/review_rB_probes.rs` (three), and
  `rB_a_loop_whose_edge_misses_the_spheroid`, appended to
  `crates/geom-brep/tests/a_spheroid_face_with_an_edge_aslant.rs`;
- a Python oracle for claim 5 (25 radius pairs), outside the kernel;
- the author's rows: geom-brep's library rows matching `spheroid`,
  `aslant`, `conic`, `ring_path`, `curvature_arm`, `chord_join`,
  `vertex_section`, `sectors` (179 green); geom-brep's integration rows
  matching `spheroid` or `aslant` (51 green; and 80 green of the wider
  filter before I stopped it at an unrelated slow row); topo's library
  rows matching `spheroid`, `sectors::`, `vertex_section`, `sector_face`
  (136 green; and 300 green of the wider filter before I stopped it at
  two slow torus rows); sweep's `a_spheroid_is_cut_aslant_by_a_plane_face`,
  `a_spheroid_is_cut_by_a_plane_face` and
  `a_spheroid_face_is_read_at_rest_as_its_spheres`, slow rows included
  (22 green);
- thirteen mutants against those rows (claim 11);
- the half-space and corner probes at `CAD_TOLERANCE_EPS` 1e-6 and
  1.37e-12.

**Did not run:**

- the whole fast set of any crate, or the slow set; clippy, the gates,
  the doc gate;
- the author's rows at 1e-6 and 1.37e-12, or at `Interval` other than
  the one row inside sweep's 22;
- a build of the state before the change (no base worktree was made), so
  "no other kind moved" was not compared answer by answer;
- the author's ten mutants;
- a touch of a conic on a spheroid beyond the PR's row; a path of the
  ring in band of a hole's edge on the image alone; a spline edge on a
  spheroid; a brick through the whole wall beyond the PR's rows;
- mutants 1, 2, 5 and 15 against sweep's rows (each was caught earlier),
  and no mutant against the whole of any crate.

**Cut short:** the "on" probe was cut to a quarter of its cases (its
oracle took 27 minutes for the quarter). Waits for the machine's build
slot took a large part of the review, which is why there is no base
build and no second pass at Interval.

**Changed in files that are not mine**, on this report branch only:
`crates/sweep/tests/all.rs` and `crates/geom-brep/tests/all.rs` (one
`mod` line each, to register the probes), and
`crates/geom-brep/tests/a_spheroid_face_with_an_edge_aslant.rs` (one
probe appended, since it needs that file's private fixtures). The mutant
switches in `crates/geom-brep/src` and `crates/topo/src` were reverted
before the commit and are kept as `review/rB-mutants.patch`.
