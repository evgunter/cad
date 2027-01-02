# Review of PR 12459, at `d4309f4aaa` against `dd113ab36e`

## Verdict: APPROVE-WITH-FIXES

No wrong body and no wrong side was found, and no decided answer of main's
moved. One headline claim is false (MAJOR 1). What it hides is a typed refusal
of the validator, and no wrong geometry.

Counts: 1 MAJOR, 3 MINOR, 5 NOTE, 9 style.

## MAJOR

**M1. A spheroid that touches a small plate does not build at rest, and a
sphere does.** DEMONSTRATED.
`work/ovoid/a-spheroid-meets-a-plane-wherever-a-sphere-does.md` ("Every pose
above builds at rest"), the PR's title line, `work/ovoid/log.md`, and the row
`crates/sweep/tests/a_spheroid_meets_a_plane_wherever_a_sphere_does.rs:176`.

- Input: a spheroid of equatorial radius 1 and polar radius 2/3, and the brick
  `[-0.3, 0.3] x [2/3, 8/3] x [-0.3, 0.3]` (y is the axis), ε 1e-9. No rounding
  and no tilt: an egg standing by its pole on a small plate.
- What happened: `union` answers a body of both parts with the touch recorded.
  `validate_pseudomanifold` then refuses it, `CensusUndecidable` of the wall and
  a plane face of the plate ("a curved face of one is within reach of the
  other, and the kernel cannot yet tell whether curved faces of two parts
  touch").
- The control: the unit ball on the same plates validates in all 24 cases that I
  drew up (pole and equator, plate half widths 0.3 to 3, whole plates and plates
  with one near end). Of the spheroids', 13 of 72 refuse: 1 × 2/3 at a half
  width up to 0.5, 2/3 × 1 and 1 × 0.1 up to 0.9. The same egg 1e-7, 1e-3 or 0.05
  clear of the same plate validates, on both trees.
- Over random touches within ε (466, 385 and 463 unions answered, at ε 1e-9, 1e-6
  and 1.37e-12), 81, 70 and 89 refuse so. All but two are where a side of the
  brick passes nearer than about the wall's own size. 207 and 187 random sphere
  touches drawn alike, near sides included, give none.
- Why no row sees it: each touching block of the suite reaches three times the
  wall's greatest radius past the touch on every side (`past`, `block`), so no
  side face of it comes near the wall.
- It is not under "What is still refused" and no row is filed. Main refused all
  of these at the boolean, so nothing got worse.

## MINOR

**m1. The long rods that now build do not all pass the validator.** DEMONSTRATED.
PR body, the second table ("Refused, now built: 206"). Of the bodies that are new
on this branch for rods cut aslant, 24 of 476 at ε 1e-9 and 170 of 1,103 at ε 1e-6
measure right and are then refused by `validate_pseudomanifold`,
`CensusUnsupported` of two edges (`Unsettled(Meter { row: EdgePairPose::Basin })`).
Example, ε 1e-9: a rod of radius 0.05, its rim 89.49 times as long as it is wide,
its tip's tangent held by a plane leaning 1.0463e-5: `∖` and `∩`. At 1e-9 it takes
a lean under 1e-3. Main gives the same finding on shorter rims (7 and 113 bodies),
and the class is filed for other parts
(`work/cpair/a-bend-and-a-taper-of-2e-4-half-angle-refuse-at-the-edge-pair-basin.md`).
The body says only that they measure right.

**m2. No row that reads a circle or an ellipse holds the margin of the exact
rise.** DEMONSTRATED, for geom-brep's unit rows and the three sweep suites;
topo's own unit rows were not run. With `conic_bend_side` made to answer by the
side of the curvature alone, with no margin
(`crates/geom-brep/src/conic_bend.rs:335`), all 25 rows of the three suites pass,
`a_long_rim_is_read_at_its_tip_and_on_its_flat_side` among them, and the unit rows
that go red are of splines and spirics. Six mutants of the rise (the half turn,
`along`, the quarter, the slide, the rise doubled, no margin) all leave the sweep
suites green. `a_conics_rise_is_its_farthest_points` catches the first five, as
numbers, and not what is decided with them. The author's own oracle of 4,001
points an edge is in the PR's body and not in the tree.

**m3. Prose that still states the bound this change removed.** BY-INSPECTION.
- `crates/geom-brep/src/extent.rs:730` and `conic_bend.rs:94` rest on
  "`conic_bend_side`'s witness", a point at the extent along the edge. There is no
  such witness now, and a conic's reading does not use the extent.
- `conic_bend.rs:9` ("the bounds its curvature keeps along the carrier"), `:38`
  ("What the carrier's curvature is bounded by along the edge") and `:42` ("a
  conic's curvature, everywhere on its carrier") describe the least curvature that
  was taken out.

## NOTE

**n1. The charge can be more than a thin disc is thick.** DEMONSTRATED on a port
of the formula and on the head's own function; no body was reached.
`crates/geom-brep/src/curvature_arm.rs:185`. No radius under the charged one was
found within what the charge reads, so the doc's claim holds. But `s·l − l²/L` was
also, on main, never more than the ray's depth in the whole spheroid (0 of some
87,000 charges), and is now (18,192 of some 438,000 rays). Example, in units of ε:
a = 2551, c = 27.68, 0.198 off the equator: the charge is 28 and no point of the
ray along the normal is deeper than 5.34. The far sheet stops it. The cone's
version of this is disclosed beside `PierceLever`
(`crates/topo/src/boolean/sectors.rs:1285`), and this one is not. I drew 1,200
edges through discs 12 to 300 ε in half height, and 600 corners on them: every one
is refused, typed.

**n2. Some refusals are now a later stage's.** DEMONSTRATED. Where the exact rise
or the touch decides, the boolean goes on, and 12 touches and 8 rods at ε 1e-9
end in `ClassificationInvariant` ("an edge was split where it touches a face, and
no piece of it was read against that face"; "a line whose ends straddle a plane
face's plane ..."). Ten nicks and 4 corners at 1e-6 end in `ResultInvalid`. All
are typed and main gives each kind elsewhere (84 touches of the first). But an
in-band reading that the caller could act on became a message about the kernel's
own state.

**n3. A cone's touch off by 1 ε, unchanged from main.** DEMONSTRATED. Case x14 of
`gen_rod.py other` at ε 1e-9 (a cone cut by a brick 1 ε off the rim's tangent):
the union's validator says `UnrecordedContact`. Main answers the same.

**n4. The PR's fixed list of reds at 1e-6.** All three are topo lib rows, which I
was told not to build, so I ran none. `work/green/` has `every_torus_touch...` as
red on main from before this change.

**n5. The closing row and the log disagree on the date**: closed 2027-01-02, and
logged under 2026-12-27.

## The claims

1. **The exact rise: held.** 900,000 edges, circles and ellipses to 1:1000,
   both ways, a hair to a whole turn, at three ε, against a closed form of
   the height stated from how each was drawn. No wrong
   side; the farthest a told
   side's edge stood on the other side was 0.12 ε; the tallest `Tangent` 0.99996 ε;
   no one-sided edge 30 ε clear was refused (main: 53,850 to 57,928 of each
   300,000). By reading, `Tie::read_down` is the one caller and asks only what it
   says: slack ties and jets take no side from it.
2. **No decided answer of main's changed: held.** The two trees side by side, each
   from its own target directory: 92,533 boolean answers common to both, over
   touches, nicks, corners, boxes, second cuts, rods, cones, balls, lenses, bored
   rods, rings, a second rod, at three ε. Every one that differs was a refusal on
   main. So did the 900,000 edges.
3. **The new bodies are right: held for volume, broken for `validate`** (m1).
   Every rod's four answers agree with an integral made without the kernel, and add
   up, also 1 to 20 ε off the tangent. The second rod, brick and cone: point
   membership and additivity only.
4. **The tangent plane: held, off the seam, but for M1.** Every plane within ε is
   a touch where it is answered; every one from 1 to 10 ε is refused; every one
   past 10 ε that is answered is clear or cut, at 1:100 to 100:1, at the poles, the equator, beside
   the seam, tilted and far from the origin. Of planes 10.5 to 100 ε clear, the
   validator leaves many undecided (249 of 381 at 1e-9), as main does and as it
   does for a sphere at 12 ε. `Toward::cap`: by reading, and through these.
5. **The charged radius: held.** 20,000 draws, each against the radii within
   reach, none under it. No nick was read with too little charge (16,306 nick
   answers, all volumes right). See n1.
6. **The departure: held.** 400,000 points and spheroids: no wrong sign, none
   within the zero read off it. The run back within the band: by reading, and
   through the nicks; a conic's own end falls to first order.
7. **No wrong body among spheroids: held.** Touch, nick, corner, several cuts and
   second cuts, turned and moved: every measured volume agrees with an integral
   made without the kernel, where there is one; corners and crossing cuts by 40 to
   60 points each, none wrong. The validator leaves some unions and cuts undecided
   (`CensusUndecidable`), nearly all on main too.
8. **Every refusal typed, none panics: held**, with n2. The only panics were of my
   fixtures, before any boolean.
9. **Boxes: held.** 540,000 boxed edges, six members each: none outside what its
   box said, where the first order ties over the whole box, which is the caller's
   condition. Booleans over a brick whose ends are boxes: 268 answers, 1,072
   members, none apart. `Dual`: 180,000 edges read as the plain scalar does;
   booleans over `Dual` were not run.
10. **Nothing charges or pads rounding: held**, by reading the diff. The constants
   are `0.56`, `1.12`, `8/27`, each from the geometry; the small ones are in tests.
11. **The tests can go red: in part** (m2). Red in the three suites: the radius for
   any slope, no departure, the support's least radius, the touch point along the
   normal. Red in geom-brep's rows: the five numbers of the rise, the own, inner and
   outer radius. Green in all I ran: the cap's width, its lean, the touch's
   curvature. `a_ball_toward_a_plane_reaches_its_farthest_and_holds_its_cap` in
   topo names the first two as its mutants; I read it and did not run it.

## Spec deviations

- Reported by the PR: a touch on the seam; a second cut of a body already in
  pieces; a curved partner. As stated.
- Not reported: M1 and m1.

## Rubric

1. Idiom and structure: 4. One reading replaced a bound, and the touch took the
   spheroid into the sphere's path without a second one.
2. Test quality: 3. Volumes come from formulas and not from the kernel, but the
   touch rows leave out the failing plate and the long rim row passes any rise.
3. Honesty of docs and comments: 3. The body is careful and its numbers hold up,
   but the closed row says more than is true, and the old bound is still described.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. Q6 found nothing past M1. Those that
matter most are S1, S2 and S3.

- **S1 (Q3, sure). A suite of touches with one size of plate.**
  `a_spheroid_meets_a_plane_wherever_a_sphere_does.rs:176` and `:295`. Every block
  is far wider than the wall, so the premise leaves out the case that refuses
  (M1). The nicks and sections use the same blocks. I would look at the other
  parity suites of this program for the same.
- **S2 (Q3, sure). The long rim's row asserts only sums.**
  `a_plane_holding_a_conic_tangent_at_a_vertex.rs:316`. What is left and what is
  taken add up to the whole also when a half space is read on the wrong side for
  both. The PR has the integral, and the row does not use it.
- **S3 (Q4, sure). A premise was removed and its citations stayed.** m3 lists
  five places. `curve_face/cross.rs:1709` and `:2042` are of the same kind and
  perhaps older (unsure): they say that a spheroid has no distance, while
  `side_at` now reads one.
- **S4 (Q1, likely). Two radii beside one point.** `curvature_arm.rs:161` and
  `:185`, `radius` and `charged_radius`, with `ChargeLever::held` and `charged`
  (`bound_side.rs`) to choose between them. Which one a reader gets depends on
  whether it knew its slope, and the descent's lever takes the first.
- **S5 (Q1, likely). Sphere or spheroid is matched in several places.**
  `census/point.rs:232`, the `on_plane` closure of `point_touch.rs`, and the kind
  pairs of `census.rs:4025` each list the two. A third ball would have to be added
  to each.
- **S6 (Q3, likely). A slack of 2e-3 against a semi-axis of 0.01.**
  `conic_bend.rs:446`. `along` may be a fifth of the small axis short and pass.
- **S7 (Q7, likely). An argument that one arm in three reads.** `extent` of
  `conic_bend_side` now only quotes the residue of a spline's or a spiric's
  refusal, and every caller of a conic still works it out.
- **S8 (Q8, sure). Empty blocks.** `conic_bend.rs:199`
  (`impl<T: Real> ConicBend<T> {}`) and `bound_side.rs:336`. Not of this change,
  but both files are touched.
- **S9 (Q5, likely). "Sphere" where a ball is meant.** `point_touch.rs:45`, `:66`,
  `:265` and `:274` still say that the face or the operand is a sphere's, after
  `sphere_is_a` became `ball_is_a`. Also one doc line of `curvature_arm.rs:141`
  is unwrapped and far past the others.

## What I executed, and what I did not

Ran: the two probes (`review/probe-probe`, built on the head and on the base) over
the inputs of `review/probe/gen_*.py`; the author's three sweep suites and
geom-brep's 31 rows of `conic_bend`, `curvature_arm` and `carrier_distance`, the
latter at three ε, plain and with mutants.

The head's binaries were built from the frozen tree **with the mutants of
`review/probe/mutants.patch` compiled in**, each off unless `probe_MUT` names it. With
none named the patch changes no value. It is not applied in this commit.

For a part of the work, runs of the two probes overlapped; nothing was timed.

Cut short: of the cones, balls, lenses and rings only 300 cases an ε were compared
(162 to 189 of them reached a boolean, most refused at an earlier cut), 400 second cuts, 200
boxes and 150 corners, for lack of time. The full 1,200 of the first kind ran on
main only, at 1e-9.

Not run: topo's lib rows (not to be built), so also none of the three reds at
1e-6; booleans over `Dual`; the sweep suites at any ε but 1e-9; the gates, clippy
and the viewer. Elliptic rims were met on one operand in most cases, and on both
only in the second rods.
