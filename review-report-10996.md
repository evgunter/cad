# Review of PR 10996 (`lathe/loft-exact-wall`), at `445865dd7c`

Diffed against main `bd8aaf0daa` with PR 10888 at `cab5c47848` merged in: what
is neither's. The first mend, `52385caa6..e843f992cd`, is read at the end.
Harness: `review-10996/`, examples of `sweep`. ε 1e-9 unless said.

## Verdict: REQUEST-CHANGES

**The wall itself is right**: the exact form is its definition to a rounding.
No Boolean gave a wrong volume. What stops it: one kind of loft passes at rest
that should not, circles of one arc lost their plainest cuts, and one digit of
an angle changed the surface (that one is mended by the delta).

## MAJOR

**M1. A loft passes at rest with an edge that turns from convex to concave
inside it.** `crates/geom-brep/src/contact.rs:3261`: `PosedRow::of` answers
`None` where a row has more knots than its own arc has pieces, so no arc rim
beside a wall that holds *another* section's joint is read whole. The loft's
cut, the Boolean's cut and tier 3 are left with seven stations.
`review_wall hidden 1124 1` (RV_SHOW=1): arcs of 25.8° under 170.1°, tilted;
tier 3 Ok, V 3.343964, and the cap rim's sine runs −0.37 to +0.35 with no
vertex. Main refuses it (`MixedDihedral`, a turn). A second one came up by
itself at an interior section (`bool 7008`, family 2). The same gap refuses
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

**m2. A ball that touches a round loft's foot rim costs 21 times main's**: 18.9 s
against 0.9, two arcs, centres −0.018 and 0.1; four arcs cost the same.

**m3. Pads.** Mostly equal; the widest 2.0 times main's. The PR's own rows give
up two targets, and only one is said in the PR's body: `encl_curved_loft_shell`'s
area pad 1.6e-6 → 5.8e-6, and the slab B∖O no longer measured at 1e-9
(`spline_subtract_intersect_census.rs`, `UNMEASURED`).

## NOTE

**n1.** `Dual64` cuts no spline wall (`CurvedBooleanUnsupported`) and `Interval`
holds no arc's weight (`CarrierWeightNotAPoint`), on main and here alike. So
the Boolean's cut has nothing to be asked at either.

## Item by item

@@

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
- M1, M2 and m1 stand in the delta: it changes neither file.

## Not run

The crates' own test suites, STEP import, the viewer and Python; matches with
struts inside an arc; `Sym`; sweeps along a path, but by reading.
