# Review of PR 11789: a plane cuts a spheroid square to its axis

Head `7fbafe10ff`, against `b45a151da6`. `ε` is the band's zero, `K = 10`.
Probes: `crates/geom-brep/tests/review_n4_{probe,same}.rs`,
`crates/sweep/tests/{review_n4_bool,n4_root}.rs`, drivers and oracles in
`review/probes/`. Mutants are `review/probes/mutant-switch.patch` (one build,
each picked by `N4_MUT`), and are not applied on this branch.

## Verdict

**APPROVE-WITH-FIXES.** No wrong body in about 8,000 booleans, no wrong
section, no missed or invented crossing. 0 MAJOR, 5 MINOR, 9 NOTE. The MINORs
are refusals of poses that a sphere builds, with words that are not true, and
one gap in the rows.

## MAJOR

None.

## MINOR

**m1. A slab that takes a small cap off a long spheroid is refused, and the
words blame the body.** DEMONSTRATED. "A slab over either pole builds" does
not hold for a cap of height `k·ε`, `11 ≤ k`, up to about `5·(c/a)`: up to
500 ε at 1:100.
`(a, c) = (1, 100)`, slab from `y = 100 − 20e-9`, ε 1e-9: `ResultInvalid`,
`Pcurve Certify ResidualExceeded MapResidual`, "the stored boundary does not
match the face". At 100 ε and 300 ε the same door escalates on
`ChartClass::Orientation`, margin `2.0e-9` and `6.0e-9`. At 1000 ε it builds.
The unit sphere builds at 11 ε and up.

| (a, c) | refused at (ε) | builds at (ε) |
|---|---|---|
| (1, 1), (1, 1.5), (100, 1) | none | 11 and up |
| (1, 10) | 11, 15, 20 | 50 and up |
| (1, 100), (0.01, 1) | 11 to 300 | 1000 and up |

The cause is not rounding. `crates/geom-brep/src/pcurve_cache.rs:14990` reads
a parallel's winding as `(a_r × b_r)·axis` over the *equatorial* radius, which
is `ρ²/a ≈ 2·k·ε·(a/c)` and not the parallel's radius `ρ`. That predicts every
margin above. Read Zero, it takes one winding for both, and the map residual
fails. The line is older than this PR, but this PR is what reaches it, and no
row cuts near a pole (`a_spheroid_is_cut_by_a_plane_face.rs:137` stops at 0.6
of the radius).

**m2. A brick with a corner on the wall is refused as an internal fault, or
as undecided, where a sphere builds.** DEMONSTRATED. This is
`a-lines-run-on-a-spheroid-is-read-by-its-chord-alone`, which the PR files at
P2 as "read in the code and not measured". Measured, egg ∖ brick with one
corner within ±0.95 ε of the wall, the rest inside:

| (a, c) | poses | build | undecided or unsupported | `ClassificationInvariant` |
|---|---|---|---|---|
| spheres of 0.01, 1, 100 | 600 | 600 | 0 | 0 |
| (1, 30) | 200 | 34 | 153 | 13 |
| (1, 100) | 200 | 53 | 114 | 33 |
| (10, 1000) | 200 | 41 | 130 | 29 |
| (0.01, 1) | 200 | 2 | 198 | 0 |

At 1.5:1 and 10:1, either way (25 poses each), 3 to 9 build. The undecided ones are
mostly `SpanRead::EndChord`. The invariant refusal says "a contact record
surviving into the result cites no decision"
(`crates/topo/src/boolean/ops.rs:6650`): the other three ops build on the same
pose. Example: `- 1 100`, brick x −0.0860..0.3389677049254144,
y −8.60..63.059586796421804, z −0.0860..0.698176014293627. The row's
consequence is wrong too: it expects the end to get no meeting, and what a
user gets is a refusal, some of it reading as a kernel bug. Nothing wrong was
built.

**m3. An edge beside a spheroid is refused in the words of a cone.**
DEMONSTRATED. `crates/topo/src/boolean/refusal_routes.rs:2515`,
`(true, _) => ConeRoots`. A box edge parallel to the axis, 3 ε off the wall of
`(1, 1.5)`: "whether an edge crosses a cone, grazes it or misses it is
undecided", with the recourse "so the edge clearly crosses the cone". There is
no cone in the model. The same pose on a sphere says "a sphere". Until this PR
no line × spheroid pose reached this match.

**m4. A slab flush on a fresh cut, wider than it, is refused, and no row files
it.** DEMONSTRATED. Cut `(1, 1.5)` at `y = 0.6`, then unite a slab standing on
that face, x and z ±3: `CurvedBooleanUnsupported`, kind Spheroid. The unit
sphere builds it. Refused at all eight heights and all ten ratios off a
sphere. A slab narrower than the cap builds. The refusal is typed;
`a-spheroid-meets-a-plane-wherever-a-sphere-does` lists the poses owed, and
this is not on the list. I did not trace the door.

**m5. The rim's choice is not tested between 1 and 10 ε.** DEMONSTRATED by
mutant. With the `PlaneSpheroidRim` margin taken at 0.11 of itself
(`crates/geom-brep/src/intersect.rs:2062`), a plane whose rim stands up to 9 ε
off the parallel's is cut as the parallel. All section rows and all six
boolean rows pass at ε 1e-9, and the section rows at 1.37e-12; one row goes
red at 1e-6. `a_plane_cuts_a_spheroid.rs:141` steps `[0.1, 0.9, 30, 1e3]`. The
code itself is right there: my oracle ran slopes of 3, 9 and 11 ε.

## NOTE

- **n1.** DEMONSTRATED. A `Parallel` is within ε of both surfaces, and may be
  far from the true section. At `(100, 1)`, 0.999 of the way up, rim 0.9 ε off
  the plane: the true section passes 2011 ε from the circle (186 ε at 0.9; a
  sphere at 0.9, 2 ε). The rows claim only the first, which is what the band
  asks. Worth a sentence at the enum.
- **n2.** DEMONSTRATED. `RESOLUTION_ROUNDINGS` does not bound a small section
  held far from the origin. With the cap at the world's origin, the miss over
  the allowance is 7.7 at `(1, 100)` and 0.99 of the way up, 201 at 0.9999;
  a sphere of 100 reaches 12 at 1 − 1e-6. The row stops at 0.99, near the
  origin. In metres these misses are roundings of the centre's distance. The
  limit raised to 0.25 (`carrier_resolution.rs:418`) is a fit to its poses.
- **n3.** DEMONSTRATED. Two mutants survive every row I ran: the pair's lever
  taken as the greatest radius at its call site (`conic_pairs.rs:339`; the row
  the body cites tests only the function), and the ray's image taken in world
  coordinates (`line_quadric.rs:769`), so the ray's half of the `ToSphere` fix
  has no row. In 14,000 rays it changed no verdict. topo's own rows were not
  run against either.
- **n4.** DEMONSTRATED. `route(Plane, Spheroid)` turning true also opens
  `replace_face_offset` on a cut face (`replace_face.rs:3632`, `:4167`). The
  PR does not say so, and no row holds it. It works: 20 offsets at four ratios
  measure their closed form, and past the pole it refuses as a sphere does.
- **n5.** DEMONSTRATED. At ε 1.37e-12, 44 of 500 slabs that should build refuse,
  near a pole or on the longest body. A sphere of 1.5 does so near its pole
  as well, so this is mostly rounding. 25 say "a site lies on no component of
  its section", which the spheres I ran did not.
- **n6.** DEMONSTRATED. At `Interval` and ε 1e-9, `(1, 100)` cut at its
  equator refuses on `TangentSide`. The author's Interval row asks 0.6 and a
  brick, and it checks that bodies finish, not their volumes.
- **n7.** DEMONSTRATED. Zones 11 to 20 ε thick on long spheroids refuse
  (`ChartSingularityUndecided`, `SolidsOverlap`); a unit sphere's build.
- **n8.** DEMONSTRATED. Of about 1,200 shallow crossings whose span end is
  within ε of the wall, 19 roots read `Inside`. Same row as m2.
- **n9.** DEMONSTRATED. A clear line refuses where it need not in 1 of 8,000
  at ε 1e-6, and in 5 of 4,000 at `Interval`, all at 100:1. Conservative.

## The claims

1. **No wrong body: held.** 4,624 slabs (every op, both poles, 1 to 100 ε from
   pole and equator and beyond, moved and home, ε 1e-6, 1e-9, 1.37e-12),
   1,848 in chains of two (zones, plates, lids, thin ones), 1,584 bricks with
   a face or corner 0 to 20 ε from the wall, inside and clear. Every built
   volume matched: slabs against the closed form, bricks against my own
   quadrature (380 bodies, worst 4e-9 relative). The slabs that built
   in the band are spheres, my controls, and measure right. What fails is refusal: m1,
   m2, m4, n5, n7.
2. **The section: held.** 10,000 cuts at three ε, f64 and Interval, ratios
   1:100 to 100:1, against 50 digits: classes right, carriers on both surfaces
   at rounding, no ellipse of equal axes. 2,000 Interval cuts hold the exact
   centre and semi-axes.
3. **The line's crossings: held.** About 39,000 lines: none missed or
   invented, no touch past ε. n9. I also checked the depth's two bounds by hand.
4. **`ToSphere`: held.** 14,000 rays, verdicts the same as before, median root
   error about halved, 4 to 9 % of roots a few roundings worse. The old image
   was re-formed in the head's binary. Interval widths were not compared.
5. **The sector's normal: held** where run. The flipped normal reds 5 of 6
   boolean rows. The readers in `join.rs`, `reduce.rs` and `neighborhood.rs`
   were read, and run only through the booleans.
6. **Refusals typed: held. True: broken** (m1, m2, m3). No panic in the
   kernel's code. My probe panicked 81 times in making its own operands (a box
   under the band's width; a moved `(1, 100)` at 1.37e-12 that is not at rest).
7. **Boxes and Dual: held** where asked. The volume brackets of 78
   cut bodies at `Interval` (four ratios, five heights, ε 1e-9 and 1e-6) hold
   the closed form, the widest 4e-9 of it; two poses refuse (n6).
   The parallel's radius by height and a line's roots have the
   right tangents at 4 ratios and 5 heights. A volume at a Dual cannot be
   asked, so its derivative is not settled. The author's Dual row does not
   reach the parallel.
8. **No charge or pad: held, by reading.** The stated reason for the radii left
   out is right: at 1.37e-12 a moved `(1, 100)` alone, uncut, is not at rest.
9. **No other kind moved: held for sections and line crossings** of plane,
   sphere, cylinder and torus (15 MB of `Debug`, byte for byte, three ε).
   Cones and other kinds' booleans were only read: topo's diff touches
   spheroid arms alone.
10. **The rows can go red: held, with gaps.** Of 16 mutants, nine
    caught: centre at the foot, one projection of the climb, shape margin
    loosened, depth's floor, depth at the origin, touch's scale, touch's
    confirmation dropped, or accepted in band, sector's normal. Caught at 1e-6 alone: rim loosened (m5).
    Survived: lever, ray (n3). Survived, and hardly visible: rim tightened by
    a tenth, shape's `h + c` as `2h`, the parallel's radius read at the
    offset, `u_ref` unprojected.

## Spec deviations

- Reported: the section from the support function and not the pull-back. An
  improvement: every margin is a length from the start.
- Reported: the aslant rim, the tangent plane and the plane along the axis are
  split off, with rows.
- **Not reported**: near-pole caps (m1), the flush slab (m4), the offset door
  opened (n4).

## Rubric

- **Idiom and structure: 4.** Follows the sphere's lane arm for arm; the
  depth's argument is right and compact. The pose type is a copy.
- **Test quality: 4.** Real mutants, wide ratios, three ε; it misses 1 to 10 ε
  of slope, the pole, and two call sites.
- **Honesty of docs and comments: 4.** The body says what was not run, and I
  found its numbers sound; "a slab over either pole" is too wide, and
  `reduce.rs:800` is stale.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for the files of the
diff. The three that matter most are marked **(!)**.

- **(!) Q4, sure.** `topo/src/boolean/refusal_routes.rs:2515` and `:2519`. A
  wildcard in a table of kinds gave the new kind a cone's name, and the
  compiler could not say so. The class is every `_ =>` over `SurfaceKind` that
  chooses words; the arcs' arm beside it will do the same when the aslant rim
  gets its lane.
- **(!) Q4, sure.** `topo/src/boolean/reduce.rs:800` still says that the
  curve × face door "refuses a spheroid or a spindle face typed (no lane
  yet)". A line has a lane now. The header at `:702` was updated, so this is
  a half-fix; other prose saying a spheroid is unbuilt is worth a sweep.
- **(!) Q1, sure.** `geom-brep/src/pair_section/conic_pairs.rs:135` and `:327`
  are `PlaneSpherePose` and `plane_sphere` again with the type changed: fields,
  `decide`, `operands`, `ball`, `section` and the three arms. The file now
  holds this shape for each of its pairs. A `radii` field is stored beside the
  surface that already holds it.
- **Q1, sure.** `curve_face/pose.rs:2180` repeats the cone's graze confirmation
  (near `:2500`), and a third is near `:2977`: decide a bound, `zero_band` on
  either sign, `in_band` on an escalation. The two newest differ only in how
  they spell the last arm.
- **Q7, likely.** `curve_face/pose.rs:2207`, `discriminant` takes
  `(a2, radius, scale)`, three bare lengths of one type, and two of its three
  callers pass one value twice and a closure that says `Ok(())`. A swap of the
  last two compiles, and only the spheroid would notice.
- **Q2, likely.** `carrier_resolution.rs:41` spends a paragraph on why one kind
  is held at 0.25 and the rest at 0.1. The bound is one constant for all kinds,
  and n2 shows that the fitted number moves with the pose. The string compare
  `kind == "spheroid"` at `:418` is how the exception is wired.
- **Q3, likely.** `a_slab_and_a_brick_build_at_interval` binds
  `_at_rest = finished(..)` and asserts nothing of the volume. It cannot see a
  bracket that misses the closed form.
- **Q5, unsure.** `intersect.rs`, `PlaneSpheroidSection::Parallel`, "the plane
  is square to the axis". It is square to within a band over the section's own
  radius, and n1 is what that hides.
- **Q6, sure.** `a-lines-run-on-a-spheroid-…` is filed at P2 on a reading, with
  no measurement. m2 is the measurement.
- **Q1, unsure.** `topo/src/boolean/slit.rs:2352` lists sphere and torus for a
  degree argument about a line that holds for a spheroid as well. It falls to
  `CarrierUnread` instead: conservative, and one more list of kinds to keep.

## What was executed, and what was not

Executed: all of the above marked DEMONSTRATED; the author's six boolean rows
at the default ε, and the section, line, routing and resolution rows at three
ε, all green unmutated.

Not executed: the workspace's fast or slow sets; topo's own rows; clippy, docs
and the gates; booleans of other kinds against the base; volumes at a Dual;
where m4 is refused.
In the range of bricks, a face 1 to 20 ε from the wall was run on ten ratios
and one seed for each ε. A container restart lost some processes; what they
were doing was run again.
