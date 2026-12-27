# Review of PR 11789: a plane cuts a spheroid square to its axis

Head `7fbafe10ff`, against `b45a151da6`.

## Verdict: APPROVE-WITH-FIXES

0 MAJOR, 3 MINOR, 5 NOTE.

No body I built was wrong. The section and the line's crossings agree with a 50-digit oracle, and no
other kind moved by a bit. What is wrong is what some refusals say, and how close to the end of a
long spheroid a square cut builds.

## Findings

### MINOR 1. An edge undecided against a spheroid is reported as undecided against a cone

`crates/topo/src/boolean/refusal_routes.rs:2515`, `(true, _) => BooleanDecision::ConeRoots`.
DEMONSTRATED (`crates/sweep/tests/review_h7.rs`, `what_an_edge_in_band_is_told`).

The input is a brick whose edge passes 3 ε off the wall of a spheroid, at ε 1e-9. The refusal reads
"whether an edge crosses **a cone**, grazes it or misses it is undecided". The same pose on a sphere
says "a sphere". The decision reported is `ConeRoots`, so its lever (`refusal_routes.rs`, "move the
parts so the edge clearly crosses the cone or clearly misses it") sends the reader after a cone that
neither part has. This PR opens the lane that reaches the arm. The class is the wildcard: a new
kind takes the cone's words with no compile error. Its partner, `(false, _) => ArcConeRoots`, will do
the same when an arc against a spheroid gets a lane.

### MINOR 2. A square cut near the pole of a long spheroid refuses, and blames the stored boundary

`crates/geom-brep/src/pcurve_cache.rs`, the polar class's `ChartClass::Orientation` gate
(`Margin::over_lever(orient, radius)`), which is #11690's code and which this PR's cuts now reach.
DEMONSTRATED (`how_near_a_pole_a_cut_builds`, `slabs_at_every_height`).

`(a, c)` = (0.01, 1) and (1, 100), a slab square to the axis, `egg ∖ slab`:

| ε | cut below the pole by | answer |
|---|---|---|
| 1e-6, 1e-9 | 10.5, 15, 30 ε | `ResultInvalid`: "the stored boundary does not match the face" |
| 1e-6, 1e-9 | 100, 300 ε | `ResultInvalid`: "the boundary is undecided" |
| 1e-6, 1e-9 | 1000 ε and more | builds |

The sphere (1, 1) builds at every one of these depths at ε 1e-6, 1e-9 and 1.37e-12, as do (100, 1)
and (1, 0.01). At 1.37e-12, (1, 1.5) refuses to 100 ε as well.

The gate reads the rim's area over the chart's equatorial radius, `ρ²/a`, which is `2·depth·a/c`
there. At 100:1 that is a fiftieth of the cut's depth. The margins printed at 100 and 300 ε (−2.0e-9
and −6.0e-9 at a = 0.01) are that number. Below ε the winding is settled by a zero, and the residual
check then catches the image. So nothing wrong is built, but the first message calls a sound boundary
a mismatch. The body says that a slab over a pole "builds at every ratio". The rows ask only for the
heights 0.6, −0.35 and −0.6. I found no row for this: `a-spheroid-thirty-times-as-long-as-wide-…`
says that at ε 1e-9 and 1e-6 bodies pass to a hundred to one.

### MINOR 3. A cut that reads as square but leans within the band refuses as a kernel fault near a pole

`crates/geom-brep/src/pair_section.rs:5638`, reached from the `Parallel` arm of
`crates/geom-brep/src/intersect.rs`. DEMONSTRATED (`leaning_cuts`).

A half-space whose plane leans by 0.1 to 0.95 ε over the section's radius is read as the parallel. At
the equator all of these build. At 0.99 and 0.9999 of the way to a pole many answer
`JoinDesync { what: "a site lies on no component of its section" }`, whose text is "A/B lockstep
invariant violated … (kernel bug or corrupt reduction)", for example (1, 1.5) at −0.9999 leaning by
0.5 ε. Some at half height on longer shapes do too. At ε 1.37e-12 the same words answer slabs that are square,
10.5 to 20 ε below the pole, in most placements.

The rim gate and the oracle agree that the circle is within ε of both surfaces, measured across them.
A site is where the true plane meets the seam. Along the wall it stands off the circle by the same ε
over the sine of the angle between wall and plane, which has no bound near a pole (this cause is by
reasoning). The class is already filed for a cylinder's side
(`work/boxfinish/a-shallow-overlap-on-a-cylinder-refuses-as-a-join-desync.md`), so this is another
member for that row and not a new defect.

### NOTE 1. The depth of a line deep inside is below what the doc says

`crates/geom-brep/src/curve_face/pose.rs:2159`: "of a line inside, no less than the depth of any of
its points". `depth_factor`'s floor (`crates/geom/src/surfaces/spheroid.rs:406`) breaks it for deep
lines: through the centre of (1, 1.5) it reads 0.75 where the depth is 1. BY-INSPECTION. It is
harmless, since only the sign and the band are read, and the statement holds near the wall.

### NOTE 2. A touch's reach is understated on a body whose sharpest radius is a few ε

`Touch::reach`, at ε 1e-9 and 1.37e-12. Where the least radius of curvature is below about 4 ε, the
end of the reach stands 6.4 to 10 ε off and not 10 or more. DEMONSTRATED (`dump_touches`,
`oracle_touches.py`): 7 of 1064 reaches. A sphere of that size should do the same by the same
reasoning, so this is not the PR's.

### NOTE 3. Slices of 10 to 20 ε refuse on prolate shapes

A second cut 10.5 or 20 ε under the first refuses as `ResultInvalid` (often
`SphereFaceRead::ArcSpanForward` undecided) for (0.01, 1) and (1, 100), and at 10.5 ε for (1, 1.5) and
(0.003, 0.004). DEMONSTRATED (`two_cuts`). It fits lengths being read on the image sphere, where they
are shrunk; I did not trace it. The slices are thin and the refusals safe.

### NOTE 4. Three sentences elsewhere went stale

BY-INSPECTION.
- `crates/topo/src/boolean/reduce.rs`, the gate's doc (about line 800): the curve × face door "refuses
  a spheroid … typed (no lane yet)". A line now has a lane.
- `crates/topo/src/meeting.rs:97`: the recourse of a refused spheroid pair lists what a plane may
  meet and leaves out a spheroid square to its axis, which now works.
- `crates/topo/src/boolean/reduce.rs`, `line_touch_inside` (about line 4744): "No other pair has
  this". A line's residual against a spheroid is convex too. The code is conservative.

### NOTE 5. Four of my mutants survive every row that I ran

- The section's lever in `pair_section/conic_pairs.rs::plane_spheroid` read as the greatest radius of
  curvature and not the least. `least_spheroid_arm` has a unit row; its use here has none.
- The graze's `bend` halved, or its `value` set to zero, in `pose.rs::discriminant`.
- `splitting/neighborhood.rs:124` naming a spheroid as a sphere in the split's refusal.

I ran the PR's rows and those of topo, geom-brep and sweep that name a spheroid, not the whole suites,
so a row elsewhere may catch one. The body's 22 mutants are not these.

## The claims

1. **No wrong body: held** for what I ran. Slabs at the equator, mid-height and the pole, 0 to ±20 ε
   off each; blocks beside the wall by a face or a corner, inside and out, 0 to ±1000 ε; two cuts in a
   row; planes along the axis; posts, bars and corners inside. Eight shapes from 1:100 to 100:1, sizes
   0.003 to 100, three placements, four ops, volumes against the closed form, at ε 1e-9. At 1e-6 and
   1.37e-12 I read the slabs of the first three shapes. No panic. What builds within the band is a
   coincidence read as one. The rows my probe marked WRONG are the probe's: a block that did not cover
   the cap, and a slack with no area in it. Blocks clear by more than 10 ε, and planes through the
   axis, build and measure right. The operations type their result as at rest; I did not validate it a
   second time.
2. **The section: held.** 6000 poses at each of three ε, sizes 1e-3 to 1e3, ratios to 100:1. No wrong
   verdict. Ellipses are within 3.8 ulps of size of both surfaces, circles and tangent points within
   0.998 ε.
3. **The line's crossings: held**, with over-refusal only. 12000 lines at each ε. At 1e-9 nothing is
   odd. At 1e-6 there are 11 refusals just past 10 ε. At 1.37e-12 there are 6 wrong counts, all at
   sizes from 7e4 to 1e5, where an ulp passes ε. Roots are within 2 ulps of size of the surface.
4. **`ToSphere`: held.** `line` replaces `offset` and `vector` for the two readers of a line, and both
   take the pair as centre-relative; the others are untouched (read). The world-coordinate mutant goes
   red.
5. **The sector's normal: held** where I looked. It is the implicit gradient, outward. Flipping it
   turns five sweep rows red. The arms in `join.rs`, `reduce.rs` and `neighborhood.rs` name a spheroid
   as one (read), except the wildcard of MINOR 1, which is in `refusal_routes.rs`.
6. **Refusals typed and true: broken** on "true", by MINOR 1, 2 and 3. All were typed.
7. **Boxes and `Dual`: held.** 4000 boxed sections (3827 read) and 4000 boxed lines (2448 read) each
   hold the answer at every member sampled. The cut rim's derivative by the plane's height is right at
   ten poses (five shapes, two heights).
8. **Rounding: held.** I found no charge or pad in the diff (read). At 1.37e-12, (1, 100) refuses some
   mid-height cuts because an enclosure at that size is wider than ε, which is what the body says and
   what the 30:1 row files. Its near-pole refusals are MINOR 2.
9. **No other kind moved: held** for plane, sphere, cylinder and torus. 48000 lines of crossings and
   sections, `f64` and `Interval`, are byte-identical between base and head at each of three ε. Whole
   booleans of other kinds were not compared.
10. **The tests can go red: mostly.** Of 17 mutants of mine, geom-brep's rows catch 2, 3, 4, 10, 11,
    12, 13, 14 and 17, and sweep's rows catch 21. Mutants 1 (the parallel's radius by the other form)
    and 5 (`u_ref` not projected again) also pass my oracle, so they are equivalent within the band.
    Topo's unit row catches 20 (the sector's normal read as a sphere's), which every sweep row passes,
    and 21 too. 18, 19, 22 and 23 survive (NOTE 5). The mutants are in `review/mutants.patch`.

## Spec deviations

- Reported: the section by the support function, and not by pulling the plane back. An improvement:
  the margin is a true distance and nothing is scaled back.
- Reported: `ToSphere::line` changes #11690's map. An improvement, held by a row.
- Not reported: "builds at every ratio" stops short of the poles (MINOR 2).

## Rubric

- **Idiom and structure: 4.** The section is small and direct, and every door is named except one
  wildcard; `discriminant`'s bare triple costs a point.
- **Test quality: 4.** Closed-form volumes, and rows that catch most mutants; no height near a pole
  and no second cut.
- **Honesty of docs and comments: 4.** The limits are stated and filed; "at every ratio" and the depth
  statement are wider than what holds.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6 and Q7. I did not exercise Q8. `*` marks what matters most.

- `*` **Two frames in one type** (Q7, sure). `crates/geom/src/surfaces/spheroid.rs:383` and `:406`:
  `ToSphere::line` returns, and `depth_factor` takes, vectors in the frame's own coordinates, where
  `vector`, `offset` and `point` work in the world's. All are `Vec3<T>`. A caller that passes
  `offset(p)` to `depth_factor` compiles and gets a plausible wrong number. Only the doc says which is
  which.
- `*` **A wildcard over surface kinds** (Q4, sure). `refusal_routes.rs:2515`, as in MINOR 1. The class
  is a match on `SurfaceKind` whose last arm speaks for one kind by name.
- **`scaled` and `scaled_locally`** (Q1, likely). `spheroid.rs:354` and `:396` do one scaling in two
  coordinate systems. The reason is real, and nothing in the names says when each is right.
- **The spheroid's and the torus's sector arms are one expression** (Q1, sure).
  `crates/topo/src/sector_face.rs`: both normalize `implicit_gradient(s, point())`, each under its own
  comment. The cone's off-axis arm is the same again.
- **A bare triple of lengths** (Q7, likely). `pose.rs`, `discriminant(…, (a2, radius, scale), …)`: two
  of the three are the same number for a sphere and a wall and differ only for a spheroid. An exchange
  of the last two would compile.
- **A looser threshold chosen by a string** (Q2, sure). `crates/geom-brep/src/carrier_resolution.rs:418`:
  `if kind == "spheroid" { 0.25 } else { 0.1 }`. The label of a printed row decides what the row
  asserts, so a renamed label silently tightens it.
- **A test title wider than its premise** (Q3, sure). `a_slab_over_a_pole_builds_at_every_ratio` tries
  three heights, none past 0.6 of the way to a pole. The case that fails is the one left out.
- **A capability that the verbs' page does not state** (Q4, unsure). `docs/KERNEL-VERBS.md` calls the
  spheroid "ruled and being built", and its list of missing boolean pairs does not name the pairs of a
  spheroid.
- **The doc of `line_spheroid_read` is longer than the function** (Q2, unsure). It argues three bounds
  and a fourth that does not hold, and one of the three needs a qualification (NOTE 1).

## What I ran, and what I did not

Ran: the oracles on sections, lines and touches at ε 1e-6, 1e-9 and 1.37e-12; the boxed sections and
lines; the base and head comparison; the boolean probes above; the PR's six sweep rows (at ε 1e-9, and
at 1.37e-12), the 29 rows of geom-brep and the 21 unit rows of topo that name a spheroid, clean and
under the mutants (topo's under 18 to 23 only). All pass clean. The binaries
for all but the first oracles carry my mutants, switched off unless an environment variable is set.

Did not run: the whole suites, clippy, the doc gate, the slow set, and the boolean probes at ε 1e-6 and
1.37e-12 beyond the slabs of the first three shapes. The chord-only reading of a line's run, which the
author filed, I did not measure.

Two things about the run itself. The container restarted midway, which killed every process; the
probes were run again from the committed sources. And while clearing a queued build of mine I matched
a process by its command line and not by its recorded id, and so ended another reviewer's wait in the
build queue (pid 29667, `target-n4`). It was queued again by its own script within seconds. No file was
touched.
