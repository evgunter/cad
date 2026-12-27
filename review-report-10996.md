# Review of PR 10996 (`lathe/loft-exact-wall`), at `445865dd7c`

Diffed against main `bd8aaf0daa` with PR 10888 at `cab5c47848` merged in: what
is neither's. The first mend, `52385caa6..e843f992cd`, is read at the end.
Harness: `review-10996/`, examples of `sweep`. ε 1e-9 unless said.

## Verdict: REQUEST-CHANGES

**The wall itself is right**: the exact form is its definition to a rounding.
No Boolean gave a wrong volume. What stops it: one kind of loft passes at rest
that should not (M1, open), circles of one arc lost their plainest cuts (M2,
mended at `9a6c8c69b`), and one digit of an angle changed the surface (M3,
mended by `e843f992cd`). With M1 mended and read, I would approve with fixes.

## MAJOR

**M1. A loft passes at rest with an edge that turns from convex to concave
inside it.** `crates/geom-brep/src/contact.rs:3261`: `PosedRow::of` answers
`None` where a row has more knots than its own arc has pieces, so no arc rim
beside a wall that holds *another* section's joint is read whole. The loft's
cut, the Boolean's cut and tier 3 are left with seven stations.
`review_wall hidden 1124 1` (RV_SHOW=1): arcs of 25.8° under 170.1°, tilted;
tier 3 Ok, V 3.343964, and the cap rim's sine runs −0.37 to +0.35 with no
vertex. Main refuses it (`MixedDihedral`, a turn). **It is not rare:
of 300 random tilted lofts (`hidden_any 1 300`, run at `9a6c8c69b`, which leaves
the reader as it was) 224 build and 7 of them hold such an edge**, seeds 45, 77,
111, 112, 134, 216, 245, most at an interior section's rim, sines up to −1.0 and
+0.85. Main refuses all seven and holds none among the 77 it builds. (I traced
the cause by print at `bool 7001` and `7002`; the seven I did not trace.) The same gap refuses
unions (`bool 7001`, `7002`: `NotTransverse`, turns with sines of 0.2 between
them; main refuses these too).

**M2. A circle drawn as one arc loses most Booleans that meet its seam or go
round it**; main builds every one.
| Pose | Head |
|---|---|
| sliced across (`verbs`, halves by z) | `SectionInvariant` |
| notched over the strut (`verbs`) | `RingIslandUnread` |
| stacked on another, same start angle (`review_more stacked`) | `SplineCrossingUnsettled`: `isolate` takes one foot an end, and a point of the seam has two |
| a hole of one arc on the cap that is joined (`rings`) | `SectionInvariant`, `SectionLoopMixed` |
| a ball whose parallel is the foot rim, centre −0.018 or 0.1 (`balls`) | out of `section_search_cells` |

**M3. One last digit of one bulge picked another surface at the limit of
degree** (`review_more ulp`): 60, 170, 110, 60° moved by 2.3e-2 in volume,
90, 30, 60, 90° by 2.9e-2 in place. Main does not move at the poses it builds.
Mended by the delta for angles within ε/2.

## MINOR

**m1. The surface still jumps where an arc's count of pieces does**, at
95.625°, with two sections and at v-degree 1. The parameter `P_k(u)` is the
rational pieces' own. A line under 95.625° ∓ 1e-7°: V 4.299474 and 4.301740
(`pieces`; closed form in `joint_jump.py`). Main jumps by the same, so it is older
than this PR. The README ("joints between
pieces ... change no point of the body") and
`a-lofts-spacing-reads-its-sections-control-points` ("three sections or more")
do not say it. No ε-fit reaches it.

**m2. A ball that touches a round loft's foot rim costs about 20 times main's** in
my build (see the note under the cost table),
18 to 20 with PRs 11052 and 11222 on both sides: 13.7 and 12.4 s against 0.68
and 0.70 (two arcs, centres −0.018 and 0.1). Four arcs cost the same on both.

**m2b. One rim loses its body where main has room for it only just**: a ball
whose parallel is the rim of a loft of three arcs (`bool 3012`, family 0,
shared) builds on main in 116 s, and head refuses it after 14 s,
`GermSectionUnbuilt`, a tube escalated.

**m3. Pads.** The median is main's own; the widest of the random runs is 3.9
times main's. The PR's own rows give
up two targets, and only one is said in the PR's body: `encl_curved_loft_shell`'s
area pad 1.6e-6 → 5.8e-6, and the slab B∖O no longer measured at 1e-9
(`spline_subtract_intersect_census.rs`, `UNMEASURED`).

## NOTE

**n1.** `Dual64` cuts no spline wall (`CurvedBooleanUnsupported`) and `Interval`
holds no arc's weight (`CarrierWeightNotAPoint`), on main and here alike. So
the Boolean's cut has nothing to be asked at either.

## Item by item

**1. The wall.** `wall` and `walls.py`: the outlines in closed form at 40 digits,
the interpolation solved on the wall's own v knots. 1, 2 and 3 arcs, stadiums,
lines beside arcs, holes, 2 to 6 sections, v-degree 1 to 5, sweeps from 1e-3 to
6.1, π ± 1e-9, three ε: every wall of the exact form (480, some seeds at two ε) lies within 1e-13
of its definition, all but four within 1e-14. No interior u knot has more than the
degree less one. The seven that do not (degree 2, up to 8e-2 off) are past the limit; some ten cut
ones I did not compare. By reading,
the common weight, the joints' factor and the dropped coefficient are right.
Sweeps of 1e-5 on their chord were refused as outlines (`NonSimple`) in four
cases. Walls that come to a point: by reading and the lane's rows only.

**2. The form.** M3 and m1. `WallFormUndecided`: read; its unit rows are sound.

**3. Booleans**, under random rigid motions, tier 3 on every result, V against
each identity and a quasi-random sum of 60,000 points. Round lofts on shared
rims with boxes, cylinders, cones, balls, tori and lofts; the same through a
wall; outlines of lines and arcs on their own feet and with every partner. 178
poses, 475 results; union, meet and A∖B nearly everywhere, the union's other order
in some 25, B∖A and the meet's other order in some ten only. **No volume off, no identity broken, no tier 3
failure.** ε 1e-6 and 1.37e-12: 23 and 17 poses, the same. Some
poses ran into my time limit (60 to 200 s) on either side. 26 poses a hair past
or short of a tangent rim, `near`, turn stretch down to 1e-7: 18 built with the
operands' volume and no uncut turn; the other 8 refused, four of them M2's.
Undecided turns: none ended in a wrong body; M1's are not undecided but unread.

**4. Against main**, paired by seed. Lost, circles of one arc aside: m2b alone.
Gained: 40 or so, most where a rim turns. Lofts: of 300 tilted ones main builds
77 and head 224, none lost; of 90 others none lost, 10 gained.

**5. The three rows.** The sheath: V − E + F = 8 − 12 + 6 holds with two turns,
and the crease's sign needs both; right. The kiss: two walls and a seam for four;
right. The bent tube leaves the cylinder along its ruling, so the rim is smooth
and P0's gap is the true stop; main refused there too. By reading, all three.

**6. Cost**, ms, medians of three, release without debug assertions, one thread,
head and main at once; `drawn` is a circle's arc through three computed points.

| Body (degree) | Rim cut | Pocket | Half cut away | Mass whole |
|---|---|---|---|---|
| **with 11052 and 11222**: circ2 (3) | 8865 → 31424 | 12019 → 36704 | 11892 → 39182 | 758 → 908 |
| two sections of 170° (3) | 2294 → 3747 | 4800 → 5456 | 3088 → 4512 | 137 → 173 |
| 60°, 90°, 75° (6) | 4415 → 10857 | 5020, no mass → 13765 | 4651 → 9094 | 791 → 369 |
| 30° throughout (2) | 1590 → 1638 | 2192 → 2264 | 2280 → 2227 | 53 → 54 |
| **without them**: circ2 | 9501 → 29968 | 13846 → 41067 | 13798 → 52305 | 766 → 912 |
| four quarter arcs (2) | 10441 → 13521 | 14519 → 19542 | 14929 → 19581 | 807 → 1097 |
| `drawn` (5) | 13122 → 25100 | 23620 → 43741 | 8838 → 17307 | 3672 → 705 |

**These are not a user's times.** My harness is an example of `sweep`, whose
dev-dependencies turn on `geom-brep/read-pins-testing`, which derives held readings
and proofs again at each ask, on both sides. So neither the seconds nor the ratios
carry over, m2's and the random runs' among them (the orchestrator gives circ2's
rim without it as about 1.07 and 2.34 s, on an earlier head). A crate of its own
retakes them.

In this build a wide round body's Booleans cost 3.1 to 3.5 times main's with both
PRs. That says nothing against the body's 2.0 to 3.3. Of 40 drawn tapers of three stations 31 take a degree
above the least, by a rounding. The random runs' median is 0.9 to 2.2, 3.1 for
discs cut by a chord. Four quarter arcs, whose form did not change, still cost 1.3 times main's without the PRs; I did not look why.

**7.** n1. No Boolean at a dual to compare; `Sym` not run.

## Style (all sure unless said)

- **S1 (Q4)** `skin.rs`, `body_walls`' doc: slabs hold "their poles and weights
  as the section curves hold them, with no arithmetic", and "adjacent slabs share
  their section's row bit for bit". Both were true and are not: each slab is
  written over its own weight, and two neighbours' degrees can be 2 and 5.
- **S2 (Q4)** `contact.rs`, `PosedRow::of`: "the image's certificate holds the row
  to one knot span a sub-arc". Not above degree 2. This is M1.
- **S3 (Q5)** `sweep/README.md` says "two kinds of segment are still cut";
  `body_walls` says three. The third is a loop to which a section gives one side
  and corners. Nor does it say that all three keep the weighted wall.
- **S4 (Q5)** `loft.rs:199`: `side_faces` lie "on the stretch of
  `LoftGeometry.walls[l][j]`". `skin_strips` knows nothing of the touching and
  whole-turn kinds, so there it is another surface (by reading).
- **S5 (Q4)** Tests cited that do not exist:
  `an_arc_whose_end_corners_turn_refuses_at_its_struts_alone` (rows in isotail and
  loftmatch; it is `..._is_one_wall_between_parted_struts`),
  `a_tight_bend_tube_sweeps_from_any_start_unless_a_ruled_crease_turns`,
  `a_tilted_circle_elbow_..._unless_its_wall_turns`.
- **S6 (Q2)** `a-stack-of-slabs-is-still-cut-at-an-arcs-joints.md` is closed, and
  its text still says "Why not yet" with no word of how it closed.
- **S7 (Q1, likely)** A rational curve as Bernstein rows by span is now three
  times: `skin::Spans`, `skin::apart`'s own rows (the delta) and
  `weighted_row::Form`. `apart` and `RowSpans::distance` are one bound.
- Q3: the lane's wall rows are computed from outlines alone, and can fail. Q6 to
  Q8: nothing further.

## The delta `52385caa6..e843f992cd`

**The fit's bound holds.** By reading: `sup|L_k|` is at most the largest
coefficient of the spline that is 1 at section k, `e_k` is the largest quotient
of Bernstein coefficients of the difference, and the sum is taken against each
section's own curve and not its last stand-in. By my own oracle (`RV_NEAR`, the
outlines at 40 digits, ε 1e-6 and 1e-9, 4 to 8 sections, chains, bulges of both
signs, uneven chords, arcs to 275°): each of the some 45 fitted walls lies
within ε/2, the farthest 0.32 ε. M3's poses are mended by the lane's own row,
which I read and did not run. With nudges of 0.4 ε in every section some walls
go over to the other surface, 5e-2 away: the step the README names.

- **d1 (MINOR, by reading)** `one_weight_within`, where a weight is no plain
  constant, asks `one_weight` with the limit `BINOMIAL_EXACT_MAX` (56). Past it
  (28 near angles of narrow arcs) that answers `None`, and the caller builds the
  *weighted* wall: at a dual another surface than at `f64`, with nothing said.
  Refuse there, or hold it over the f64's fit.
- **d2 (NOTE, by reading)** Below that a dual holds the exact wall at a degree the
  readers were found not to reach (9 and up), where `f64` holds 7. Its topology is
  the same, one wall. The nets differ, so a comparison of stored numbers between a
  dual's body and an `f64` build of the same loft no longer holds; `copy_out`'s own
  rows hold no loft.
- M1 and m1 stand in the delta.

## The delta to `9a6c8c69b` (one-arc loops)

**Good.** M2's poses build with main's volumes: `verbs` (sliced, notched over the
strut, cut twice), `rings` (a hole of one arc, on every partner), `stacked` in both orders from the same start, 1 rad apart and half a
turn apart, so that one's joint stands on the other's strut, and `balls` at
−0.018 and 0.1 (18 and 20 s: m2). A circle of one arc under one of two and the
other way (`review_more unlike`, struts by hand): V 2.2933626, the closed form,
and it slices and notches at either end. `halved` is right by reading: a knot of
full multiplicity at 1/2, no point moved. The README says the *Not yet*, and that
one loft has two surfaces at two scalars; d1 is not said there.

## Not run

The crates' own test suites, STEP import, the viewer and Python; matches with
struts inside an arc but for `unlike`; `Sym`; sweeps along a path, but by reading;
a fillet or a shell of a round loft refuses on main and here alike.

## The delta of M1's mend and the merge with main, at `2ff5861a05`

**M1 is mended: `47ce5385c` is right.** The merge has lost one kind of loft (MAJOR
below). REQUEST-CHANGES for that alone.

**The mend, read.** "Nearest breakpoint" is safe. Of two knots about a joint the
nearer is written as the joint and the other keeps its own side of it, so their
order stands; a sliver of a rounding's width whose middle rounds over the joint is
read by the next sub-arc's polynomial run on, as in the certificate. A joint with
no knot of its own lays two joints on one place, and that is the image
certificate's refusal (`weighted_arc_row`, the same `lay_joints`, its answer
decided in metres), which stands before this reader. NOTE: `PosedRow::of` drops
`lay_joints`' answer; a word that the certificate has decided it, or a `None` past
half a sub-arc, would keep that from resting on the caller. By reading, not run.

**Hidden turns: none left.** Main's side of the merge is `1fc0ccfb0d`.
| Run | Built | Hold a turn |
|---|---|---|
| `hidden_any 1 300` at ε 1e-6, 1e-9, 1.37e-12 | 221, 235, 235 | 0 |
| `hidden_any 5000 400`, 1e-9 | 322 | 0 |
| `hidden_any 9000 1200`, 1e-9, sines from 1e-5 | 960 | 0 |
| `hidden 20000 1500`, 1e-9, sines from 1e-5 | 1065 | 0 |

The seven seeds build at 1e-9 and 1.37e-12; at 1e-6 six do, and 45's outline is
undecided there. `hidden 1124` builds and is clean. Nothing that built at
`9a6c8c69b` is refused at 1e-9, and 11 more build. `bool 7001` and `7002` build. Of
50 stacks on their own outline (lines and arcs, discs cut by a chord) every one
unites, meets and subtracts, each volume within its pads of the sum, tier 3 Ok, no
turn left inside an edge. `bool 3012` (m2b) builds, 10.1373186, main's volume.

**MAJOR, M4. The merge refuses a loft that main builds: a segment that comes to a
corner in two neighbouring sections** (`review_wall corners 0 0`): a square over two
triangles, v-degree 1, the square's second side to one corner of both. Main
4.06, 9 faces; head `Skin(TooFewSections { have: 0, need: 2 })`. Main allows such
a slab (it has no wall) and gave `section_slab` its `any` side for it; the exact
branch of `body_walls` calls `slab_rows` first (`skin.rs:3086`), which makes no
sides compatible. Such a slab wants the `any` row, or none, before `one_weight`.

**The merge's other hand-written parts**, read: `part_at_turns` keeps the cuts made
before a refusal and leaves the turning piece whole; `explore`'s two arguments;
the seams' docs; `held_weights`. Right. The strut that wrapped a closed wall is
gone with nothing left to reach it.

**`627ee808b8` and `2f1d56ebad`** (a long side read in parts), read only: cutting a
row's own line changes no point and is certified afresh; the parts cover the
strip, and a sign is taken only where the hull of all of them has one. Right.

## The last delta, `2ff5861a05..6a1b263b19`: APPROVE

M4 is mended, and nothing new of weight was found. The diff was read in full. Main
is `1fc0ccfb0d`, the merge's other side. All runs are at ε 1e-9 unless said.

| Run | Result |
|---|---|
| `corners` | both build, 9 faces: 4.06 and 4.2253722 (main 4.06, 4.2253719) |
| `stacks`: 10 plans of squares and triangles, arcs 0, 60, 130, 200° | 40 of 40 on main's volume within pads, no hidden turn |
| `hidden_any 30000 400`, sines from 1e-5 | 324 built, 0 hold a turn |
| `hidden_any 31000 200` at 1.37e-12; `32000 200` at 1e-6 | 160 and 152 built, 0 hold a turn |
| `rings`, one-arc circles among them | 60 of 60 build |
| `verbs`, 1 and 2 arcs, against main | 63 pairs each: the same 21 refused on both sides, volumes agree |
| `verbs`, 1, 2 and 3 arcs: the two parts against the whole | 36 of 36 within the three pads |
| `balls`: 2 and 3 sections, 1 to 3 arcs, six centres | 36 of 36 build, volumes on main's within pads |
| `bool 9000`–`9014` with one-arc lofts | no flags |
| random balls through a shared rim, `9100`–`9129`, against main | 60 build on both, 24 refused on both, 3 empty on both, 3 (seed 9103) build here only; none lost, no volume apart |

Pads on the random balls: median 1.0 of main's, greatest 3.3.

**NOTE, n1 (likely). Balls through a rim cost more than on main**, in every pose of
`balls`: 1.6 to 4.7 times, median 2.9 at centre 0.32 and 3.8 at 0.6, where a pose
takes 12 to 38 s here and 5 to 12 s there. On the random balls the median is 1.7.
Both sides are examples of `sweep` at opt-level 1 with `read-pins-testing` on,
and the two sides of `balls` ran at different loads, so neither the seconds nor
the ratios are a user's. This is m2, much reduced (centres −0.018 and 0.1 took
18 to 28 s and take 2.5 to 4). A timing on a user's build would settle it.

**NOTE, n2 (sure). Two halves of a round loft do not reunite** (`verbs`,
"reunited"): `Escalated` on `Coincidence(SectorSide)`, `PierceCurvature` or
`LeverArm(Seam)`. Main refuses the same poses for the same reasons.

A correction to the harness: "sum off" left out the whole body's own pad, so
"cylinder halves by x" read as 6.2e-8 off with 3e-13 allowed. The halves are the exact
segments to 12 digits (1.830062125699, 1.311530527891), and the whole is within
its pad of 3e-6. The print now counts all three pads.

Not run: the crates' own suites, `Sym`, STEP import, the viewer, Python, path
sweeps, the `Span` count over the loft set (the lane's figure is not checked), and
the merge with PR 11775.

### Style

Exercised by reading the delta: Q1 to Q8. No findings.

## `6a1b263b19..707b85f978`: APPROVE

Two losses mended. No false "clear", no false meeting, nothing that built before
refuses. Both diffs were read in
full. The rows of the two changed modules, 70 with the new ones, pass at the three ε.

**1. A plane clear of a wall all over** (`wall_touch::stands_clear`).
`review-10996-last/clear_rows.rs`: 600 random walls (degree to 4 by 3, weights 0.4 to
1.6, inner knots) bulged toward the plane, tilted to a corner, or bulged away
under a tilt, some rough, on planes turned at random. The wall's lowest height is
found apart, by a refined lattice. Clear, of those at each gap:

| Gap, ε | −20, 0, 0.3, 1.1, 3, 9, 12, 19 | 21 | 25 | 40 | 1e3, 1e5 |
|---|---|---|---|---|---|
| ε 1e-9 and 1e-6 | 0 of 392 | 43 of 43 | 43 of 43 | 34 of 34 | 88 of 88 |
| ε 1.37e-12 | 0 of 392 | 38 of 43 | 38 of 43 | 32 of 34 | 88 of 88 |

The same from either normal in all 1,800. What it misses goes to the reading it
would have had. Trims: it reads the whole wall, so a trimmed face is clear where it
says so. The net and the plane are the same pose's, moved together. It
runs after the in-band refusal, which it cannot override.

End to end, `review_wall slabs`: a slab off a barrel's belly, and off its rim alone,
−1e4 to 1e6 ε, 2 and 3 arcs, turned or not, at the three ε (at 1.37e-12 the run was cut
at 67 of 144). From 12 ε up all build apart at the sum of the volumes; at 1.1 and 3 ε
all refuse; at 0 the rim, and half of the bellies, stand as a touch. `6a1b263b19`
gives the same at 1e-9: these poses do not show the loss that was mended.

**2. The walk halves on** (`curve_pair/walk.rs`, `reads_nothing`). It never drops a
piece: it halves, or reads as before. `review-10996-last/pairs_rows.rs`, before and after:

| Pairs | Changed |
|---|---|
| 1,440 straight uneven rows, three ε: end to end, apart, beside, crossing at 1e-6 to 1 rad, overlapping | 12, each one refusal for another. No crossing lost, no false meeting |
| 1,800 pairs of pieces of the PR's own two rows, a few roundings off, cut anywhere | 73 of 900 joined pairs refused `Window` and now meet once, at the joint. 217 pairs 1 to 10 ε apart refuse and 683 farther read none, as before |

It ends: each halving counts against `PIECE_BUDGET` (4,096), so the most a pair that never
reads can cost is what any exhausted pair does. The dearest I found is 89 ms, against 108
before; the totals are 16.7 and 16.5 s (opt-level 1, read-pins on).

**Paired random Booleans**, `bool 40000` and `41000`, cut at the time limit: 112
volumes on both, 23 refused on both, 4 empty on both, no pad moved, time 1.0.

- **NOTE (sure).** `curve_pair` module doc (`walk.rs:62`): "every piece the walk does
  not clear ends at such a pair" now has the halving before it; the sentence still
  holds, on a line left unwrapped at some 100 characters.

Not run: the loft set since the walk's change (nor did the lane), the STEP rows
that the walk's change is for, the slab poses the tracker row names.

Style: Q1 to Q8 read over the delta. `stands_clear` and `wall_touch` walk the chart by
two loops of one shape (Q1, likely); no other finding.

### `707b85f978..a83e65e39d`: APPROVE

One assertion in `a_brick_through_what_a_cut_took_from_a_loft.rs`: a union's volume is
within the pad its reading states. The commit says that it was not run. Run here: all
ten rows of the file pass at 1e-9 and at 1e-6. At 1.37e-12 six pass; the other four did
not finish or were not run (`an_edge_beside_the_trim_has_its_outcome` was cut by a time
limit of mine; `an_edge_ending_on_the_trim_or_along_it_refuses`,
`an_edge_in_the_wall_past_a_cut_clear_of_it_meets_no_face` and
`an_edge_lying_in_a_wall_still_there_refuses` were not reached).

NOTE (sure): the pad leaves out the rounding of the faces' sum
(`MassProperties::volume_pad`'s docs), so the row's `1e-12` is what carries it once
PR 11816 makes an uncut wall's pad some 1e-13. It suffices at this size.
