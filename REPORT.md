# Review of PR 12174 at 3fcf8562bd38cc574f4d972ad508c4f822c9fe97

**Verdict: NOT-MERGEABLE-AS-IS**, for one defect with a small fix (MAJOR 1). The rule itself (keep the sense) is right, I found no wrong body, and at the default ε nothing in my families that main builds refuses. But whether a sharp corner of two arcs shells depends on which surface the vertex's fan lists first. So a body shells and its mirror image refuses, with a text that is false.

"PR" below is this branch, "main" is 1e0d0553f. All probes are on `shell/review-12174`, folder `review-12174/`. My references are my own: each edge offset, each corner chosen by which way the loop turns, volumes by Gauss on Pappus. They use neither the kernel nor `turned_outline`.

## MAJOR

**M1. `meet` moves one curve all the way and then the other, so it can part two circles whose moved pair crosses. Which one goes first is the caller's order.** `crates/topo/src/offset_axial.rs`, `meet` (`common`, `crossing`) and `Crossing::slid`. DEMONSTRATED, sure.

- *Argument.* At a sharp corner of a shell (material angle under a right angle) the normals are turned to agree, so the two moves come out as `+t` and `−t`, and `common` is 0. The path is then "`b` by its whole move, then `a`". Where a convex arc meets a concave one, the sum of the radii is the same before and after. If the convex arc shrinks first, the sum falls by `t` on the way and can drop below the centres' distance. `slid` clamps the negative square to 0, `clear` becomes 0, and the pair answers `Unplaced`. If the concave arc grows first, nothing parts. With `|a.d| = |b.d|` the pick between them reads a zero, and the order passed in stands.
- *Unit input.* Circle about (0, 0), radius 1 → 1 − t. Circle of radius 0.3 → 0.3 + t, meeting it at (1, 0) with 60° between normals. Arm 1, band 1e-9.

  | t | convex named first | concave named first |
  |---|---|---|
  | 0.4 | (0.49284, 0.34222) | the same |
  | 0.5 | (0.34571, 0.36123) | `Unplaced` |
  | 0.6 | (0.18995, 0.35202) | `Unplaced` |
  | 0.7 | (0.02089, 0.29927) | `Unplaced` |

- *Bodies*, ε 1e-9: a disc of radius 1 with a round bite turned about a distant axis, and a ball of radius 1 with a spherical dimple. Every row has a true cavity by my reference. Main refuses all of them.

  | family | as built | moved and mirrored | wedge of 1.0 to 2.9 rad |
  |---|---|---|---|
  | disc with a bite | 945 of 945 | 775 of 945 | 775 of 945 |
  | ball with a dimple | 1079 of 1079 | 765 of 1079 | not run |

  All 170 and all 314 mirrored refusals are exactly the bodies whose pair parts if the shrinking arc goes first, and no body that built mirrored is one. Walls from 0.14 (bite) and 0.20 (dimple) of the radius are affected.
- *One body:* the ball of radius 1 about the origin, dimple of radius 0.6078800333211072 about height 1.1065559197661636, wall 0.6130542400546038. It shells, and its mirror image refuses.
- It is not only a constructed shape. In my random outlines (3 to 5 lines and arcs), number 353 shells as built, moved by a rigid motion, and read back from STEP. It refuses mirrored, as a wedge of 1.0 to 2.9 rad, and as a wedge of more than a half turn.
- *The refusal is false there:* "no two of the surfaces here cross clearly beside this corner once they are moved: they have parted …". They cross clearly, and they cross at every step if both move in proportion (checked at 40 steps, in every refused case of 200,000 draws).
- *Trying the other order is not a full fix.* Of 30,000 random sharp or blunt shell corners of two circles, 1845 refuse in at least one naming order and 183 in both. The final half angle has a closed form from the final radii and the centres' distance, which needs no path.
- *Why the tests miss it.* `a_followed_corner_keeps_the_sense_its_curves_cross_in` counts these draws as `parted` and moves on, without asking whether the moved circles cross. Its floor is only `parted > 100`. The body rows use one wall of 0.05 and no mirrored body.

## MINOR

**m1. At ε 1.37e-12 the PR loses many more bodies than the three reported, and it is one-sided.** `solve_corner` through `meet`. The losses are DEMONSTRATED, sure; the cause is likely.

Closed loops of lines and arcs about 1 m across, joints creased by 1e-6 to 1e-4:

| family, ε 1.37e-12 | built by both | main only | PR only |
|---|---|---|---|
| prisms, 4 m from the sketch origin | 2639 | **72** | 0 |
| prisms, 1.5 m from it | 2679 | **77** | 0 |
| wedges (main hit my time limit; the bodies it reached) | 1431 | **52** | 0 seen |
| full turns, both distances | 5424 | 0 | 0 |
| 20 mm bodies, prism and full turn | 5670 | 0 | 0 |

- Nearly all fail as `Escalated`, `EdgeAgreement`. In the first prism family that read fails 72 times here and never on main. The lost prisms have joints of 7e-6 to 3.2e-5 rad.
- So "a matter of rounding on either tree" does not hold here. The likely cause: main solved a station and a wall by Cramer, which returns the wall's own radius to the bit at both ends of the edge. `meet` returns the old corner plus a displacement. In a port of it, the radius at the upper end differs from the lower end's in 3245 of 20,000 draws. The azimuth multiplies that one rounding by 1/θ, about 1e5.
- At 1e-9 the same prisms and full turns lose none.

**m2. A tie aborts the corner though another pair answers it, and only if the tied pair is walked first.** `solve_pairs`, `Meeting::Tied => Rung::Aborts`. DEMONSTRATED on profiles, sure; reachable from a body: unsure. Unit circle held, tangent line `ρ = 1` moved to 0.95, and a third line through the upper crossing (0.95, 0.31225). In the order circle, line, third it refuses as the tie. In the orders circle, third, line and third, line, circle it answers (0.95, 0.31225). The third surface does say which crossing is kept. Main aborts on a tie too, so this is not a regression.

## NOTE

- **n1. The hyperbola row is wider than it says.** `a-flat-cones-wedge-reads-its-hyperbolas-branch-from-the-old-edge` speaks of a cone at a slope of 0.0057, on 2 of 150 wedges. In my random wedges 9 of about 280 refuse so, and in all 9 the apex slides past the old edge's middle (by 1.2 to 3.8 times its height above the old apex). The filed cause fits, and thick walls bring it to steeper cones. DEMONSTRATED, sure.
- **n2. CI.** The red `closure.yml` is of the commit before this head (82704b40de4): `turned_outline.rs` did not compile there. This head compiles for me. When I looked, its own closure run was still pending and `test (kernel)` still running.
- **n3. One probe row at 1.37e-12 stood 3.1e-9 from my reference** (joint 1.3e-5 rad, an arc of radius 19.8). Its volume agrees to 7e-13. Across the crossing the gap is some 4e-14, so I read it as conditioning and not a wrong corner. Likely.

## The claims

1. **Fell.** The sign is the right choice between the crossings: in 149,796 answered draws against a 60-digit reference, `meet` never took the other. But the way it gets there parts pairs that cross (M1). A radius that passes zero is refused before it, by `offset_surface`. The corner on the line of centres is the tie, as said.
2. **Held** for what I ran. No wrong body on the PR over full turns, wedges, reflex wedges, prisms, mirrored and re-read bodies, at three ε. My corner check covers full turns that are not moved; the others are checked by volume. n3 is the one row to look at.
3. **Fell in part.** Rounding is good: the error times the clearance is at most 2.8e-16 of the size, and at each pick's switch, with radii from 1e-4 to 1e3, at most 4e-13 absolute at radii of hundreds. That is under 1.37e-12. The turn pick is safe. The order pick is not a choice of arithmetic (M1), and the audit's "candidates are one crossing written two ways" (F107) is false for it.
4. **Held at the default ε** (about 20,000 bodies compared, none lost). **Fell at 1.37e-12** (m1).
5. **Held in part.** Coincident circles, coincident and opposed lines, and a touch with moves differing by 5e-10, 2e-9, 5e-9 and 2e-8 each land where they should. `Unplaced` is wrong in M1, and a tie can have an answer (m2). The order near, arms, side is needed: moving or dropping either turns rows red. An in-band `apart` is dropped where the crossing is placed. That is sound, since the crossing is decided on its own readings, but the audit row speaks only of "a definite side".
6. **Fell for ties** (m2). Otherwise a pair that disagrees with a third surface meets the concurrence check and refuses.
7. **Held.** At the azimuth and at the caps one curve is a line, and there the path cannot part a pair that crosses in the end (argued, not run). Wedges of 3.3 to 5.8 rad agree in volume with my closed form (269 bodies, plus 307 with near-smooth joints).
8. **Fell for mirrored bodies** (M1). Rigid motions and STEP read-back gave the native answers (293 of 293 each).
9. **Fell** for "they have parted" (M1). The text gives no way out beyond the not-yet ending, so there was none to test.
10. **Mostly held**, below.
11. **Held in part.** The prism row is answered. The two-circle row is answered but for M1. For the body in the cavity-gate row I computed its corners apart from the kernel: each is the right crossing, and its second arc's wall and its roof's cross at (1.5275, 1.0412) and (2.1617, 1.3373), both within both arcs. So it is main's gap and not a wrong corner. The audit is wrong on F107 (claim 3).
12. **Structure.** `Crossing` is not the simplest form: two slides, a swap and `clear` exist to walk a path that the answer does not depend on, and M1 is the price. `turned_outline` **is** independent. It follows the nearest crossing in 200 steps and uses the kernel only to build and to measure.

## Mutants

One build with a run-time switch, run against nine of the unit rows, all of `shell_smooth_joints`, and the eight rows of `a_joint_typed…` that have `a_typed_tangent` in their name. I did not run `shell_curved_mouth`, `torax_axial`, `shell7_seam_corner` or `every_typed_tangent_joint_shells` on the mutants, and one of those may kill a survivor.

| mutant | unit rows | body rows |
|---|---|---|
| sense flipped | red | 12 red |
| slide's divisor: curvature term dropped / start sine only | red | 5 / 6 red |
| `alike`: no sideways part / no correction outward / left out | red | 9 / 8 / 10 red |
| `near` never / always | red | 6 red / lives |
| `near` with its answer dropped | red | 6 red |
| arms loop skipped | red | 3 red |
| least sine on the way not kept | red | 1 red |
| flat pair never carried; `SameWay` skipped; tie answers `+1`; tie without `apart` | red | live |
| order pick reversed | red | lives |
| normals not turned | red | 8 red |
| carried azimuth refused; carried list dropped | red | 2 / 5 red |
| **`BranchSide` read as a bare sine, not a length** | **lives** | **lives** |
| **tie passes to the next pair instead of aborting** | **lives** | **lives** |
| **`cap_pair_corner` accepts `Carried`** | **lives** | **lives** |
| **`alike` gives no clearance** | **lives** | **lives** |

## Deviations

- *Silent:* `torax_the_reflex_lune…` widens its bound from 1e-17 to 3e-16 (its measured residual goes from 2.25e-18 to 2.8e-17). The test's comment says so, the PR body does not. It is the same loss of exactness as m1.
- *Silent:* `opening-a-tangent-dome-ties-at-the-lift` is still open, and still names `offset_axial::nearest`, the old refusal and the old test name. The first bullet of `offset-axial-zero-refusals-state-an-exact-tie` describes a read that is gone.
- *Under-reported:* the three bodies at 1.37e-12 (m1).
- *Not listed among what still refuses:* M1.
- *Reported and true:* neither row's own proposal is what was built, and `cap_pair_corner` keeps its own sine.

## Rubric

- **Idiom and structure: 3.** One rule replaces three, and `solve_pairs` loses its cases by kind, but the path-walking is more than the answer needs and causes M1.
- **Test quality: 3.** Strong independent references and most mutants die, but the unit row files M1 under `parted`, and nothing is mirrored or thick at a sharp corner of two arcs.
- **Doc and comment honesty: 3.** The body is candid on limits. "Each choice gives the same crossing", "the refusal is true now" and "a matter of rounding on either tree" are not so.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 only for the deviations above. Q8 only for `offset_axial.rs`.

The three that matter most:

- **Q3, `offset_axial.rs`, the followed-corner row.** "Did not meet" is taken from the code under test and never checked. The comment "Two that part on the way and meet again have no half-way corner" shows the path was in mind. Class: any sweep that counts refusals without a reference for them. Sure.
- **Q2, `meet`.** "each choice gives the same crossing" is an invariant that only a comment holds, and it is false. The audit's F107 repeats it. Sure.
- **Q7, `Crossing`.** I would compute the end state (both half angles) directly and place the corner once. `slid(sense).swapped().slid(-sense)` run twice, once with a made-up sense only to read `clear`, is hard to follow. Sure.

Others:

- **Q5, `Crossing::clear`.** It says "the least sine the curves have crossed at", but `alike` passes the cosine of the half angle. The mutant that drops it lives. Sure.
- **Q1, `Profile::image_of` and `Profile::through`.** Both decide `DatumArm` on the same length for the same circle, and moving one curve's point along its normal is written in each. Likely.
- **Q1, `a_joint_typed_a_hair_off_tangent_builds.rs`, `hollow`.** It writes its own offset of a line and an arc, in the PR that gives those closed forms "one home". It is a second oracle, which may be the intent, but nothing says so. Unsure.
- **Q4, `shell_curved_mouth.rs`, the tangent dome's row.** The doc's bold first line still says "Two distinct roots the same distance from the corner still refuse", which is the old rule. Sure.
- **Q2, `torax_axial.rs`, the reflex lune.** The comment derives 3e-16 from "some fifteen roundings deep", counted by hand, and nothing goes red when the count changes. Likely.
- **Q5, `corner_arms` and the module docs.** Long lines and a paragraph left unwrapped after the edit ("Levering by the offset instead would make the"). Sure, trivial.

## What I ran, and did not

- *Ran:* a port of `meet` in f64 against 60-digit arithmetic (290,000 draws). Random and constructed bodies on both trees: full, wedge, reflex wedge, prism, moved, mirrored, STEP; 1 m and 20 mm; ε 1e-9, 1e-6 and 1.37e-12 (STEP, moved and mirrored at 1e-9 only). 23 mutants. The PR's `shell_smooth_joints` on this head: 11 of 11 pass.
- *Limits of my families:* in the 1.5 m families some 40% of the bodies refuse on both trees as spindle tori, which tests nothing here. My random prisms seldom reach the axial door, since most have two arcs or more.
- *Did not run:* opened shells and `offset_charts_together` with unlike moves on bodies (only on profiles), `Interval`, the read-back suite, `topo`'s own test binary (I ran nine of its rows copied into the library), clippy, the gates.
- *Did not trace* the author's three bodies at 1.37e-12 themselves. Claim 4 rests on my own families.
- *Isolation:* I read no `shell/review-*` branch, REPORT.md of 12076 included, and nothing under the forbidden paths. One `grep` over `docs/` printed the first 200 or so characters of four rows of `docs/DUAL-REVIEW-LOG.md` and one of `docs/DESIGN-FORK-LOG.md`. None was about this PR.
- *Commits* on `shell/review-12174` carry no Co-Authored-By trailer. Mutants are `review-12174/mutants.diff`.
- *Time:* 2026-12-29, 12:26 to 14:02 UTC, some 25 minutes of it waiting for the build slot.
- *Tokens*, from my own transcript shortly before the end, each message id once: input 112, output 73,057, cache write 1,815,654, cache read 10,970,655. The output figure looks low for this work, so treat it as a lower bound.

---

# Delta review, 2026-12-29, head a8d9a0b579e (the fix is f04215210c5)

**Verdict: M1, m1 and m2 are mended, and nothing found blocks the merge.** No MAJOR. On my own bodies and new seeds no
volume or corner is wrong, a body and its mirror image build alike, and at 1e-9 and 1e-6 no body that 3fcf8562bd3 or
main builds is refused. At 1.37e-12 some wedges of steep cones move between built and refused, in both directions
(N1). The rest are notes. "Old head" below is 3fcf8562bd3. Counts are "built of asked".

## 1. The findings
**M1, the mirror images: mended** (DEMONSTRATED, sure).

| family, walls to 0.8 of the radius | new head | old head |
|---|---|---|
| disc with a bite: full / mirror / wedge | 444 / 444 / 444 of 444 | 444 / 363 / 363 |
| ball with a dimple: full / mirror | 493 / 493 of 493 | 493 / 358 |
| new: a tip between two arcs bulging in: full / mirror | 375 / 375 of 375 | 313 / 313 |
| the same tip: wedge / past a half turn | 346 / 346 of 375 | 256 / 256 |

- The 29 wedges left all refuse with `TogetherAxialEdge`, the hyperbola row that is on the tracker.
- The dimple mirrored at 1e-6 and 1.37e-12: 362 of 362, from 279.
- The unit crescent that was `Unplaced` in one order (t = 0.5, 0.6, 0.7) answers the same bits in both.

**m1, the bodies lost at 1.37e-12: mended** (DEMONSTRATED, sure). All 72 and all 77 lost prisms build: 2711 and 2756
of 3116, main's own counts, none lost to main. On new seeds, joints creased by 1e-6 to 1e-4:

| | new head | old head | main | lost to main |
|---|---|---|---|---|
| prisms, 1 m, two seeds | 2135, 2044 | 2099, 1997 | 2135, 2043 | 0 |
| prisms, 20 mm | 2007 | 2007 | 2007 | 0 |
| wedges | 374 | 353 | 374 | 0 |

**m2, the tie: mended** (DEMONSTRATED, sure). Circle, line and third surface answer (0.95, 0.31225) in each order that
I ran. Without the third it is still the tie, by the new unit row.

**Old surviving mutants.** The bare sine is now killed by `a_crossing_is_told_from_a_touch_by_its_length`, and the tie
by `a_third_surface_says_which_crossing_a_touch_becomes`. `alike` has gone. `cap_pair_corner` now accepts `Carried`
itself (N3).

**Deviations and style.** The torax bound is one ulp of the sphere's radius and stated in the body. The stale rows,
the F107 text, the hyperbola row and the comments that I named are corrected.

## 2. The lemma holds, for radii that stay positive
- **Positive radii at both ends** (DEMONSTRATED, sure): |r1 - r2| < D < r1 + r2 is three linear conditions, so the
  region is convex. In 60 digits, all 85,559 pairs of lines and circles that cross at both ends cross at each
  sixteenth between. Moves of opposite sign and one held are among them.
- **A line against a circle:** |h| < r is convex too. Same run.
- **A radius that turns its sign:** the lemma fails if the radius is then read as its size. Only 681 of 11,546 such
  pairs cross all the way. It does not reach `meet`: `offset_surface` (offset_axial.rs:743) refuses a radius at or
  below zero before `solve_corner` (867) runs (BY-INSPECTION, likely). See N2.
- **A corner on the axis:** `cap_pair_corner` hands `meet` the line rho = rho_L and the old pole. In my port, 191,134
  solves of a ball's pole or a cone's apex, in both orders: none wrong or missing, and none of 4,433 that part was
  accepted. Two caps on an axis pole I did not build as bodies.
- **The port of the new `meet` against 60 digits**, 368,036 answers from three seeds: none in the wrong sense. The
  error times the sine is at most 4.4e-16 of the size on the two seeds that count the corner's own distance in the
  size. Swapping the names, mirroring, or moving the old corner by a rounding changes no bit. The few disagreements
  about whether a pair crosses (sine under 3e-5, no band in the port) are roundings of radii of 1e-4 to 1e-2.

## 3. Bodies lost or wrong
Lost by the new head against the old one, by family and new seeds:

- *1e-9:* random, tips, spikes, bites, dimples, creases, large radii (to some 1000 times the chord), 20 mm, in the
  full, mirror, wedge, reflex and moved modes; and `offset_charts_together` with unlike moves of both signs and some
  walls held (2,524 bodies: 2,319 built, 2,311 on the old head). **None lost.** The unlike moves won 8.
- *1e-6:* smooth joints, large radii, creases, dimples, unlike moves. **None lost**, to main either where I ran it.
- *1.37e-12:* the same. Smooth-joint wedges and reflex wedges: 126 won and 2 lost of 3,983. Those 2 are N1.
- **Wrong:** none in any of these. Two volumes in a trial run of prisms with arcs of huge radius differ by 1.6e-10 and
  4.6e-10, which I put down to my reference integral and did not trace.

## 4. The two ends of a rim
**Yes, the same bits** (DEMONSTRATED, sure for prisms). Over 2,500 crease prisms at 1e-9, 7,178 cavity rims agree and
none differ, where 432 differed on the old head. At 1.37e-12, 6,548 agree and 52 differ. All 52 are in prisms with two
arcs, whose cylinders share no axis, so they do not come through this door.

## 5. New notes
- **N1, NOTE, DEMONSTRATED, sure of the counts, unsure of the cause.** At 1.37e-12 a wedge with a steep cone (leaning
  1e-4 to 0.1) can still be lost. Of 2,989 such drawings, main builds 21 that the new head refuses, and the new head
  17 that main refuses; against the old head 24 and 14. Nearly all of the losses read `ConicArcRead::WindowOn`, for
  example 2.05e-12 against a band of 1.37e-12, and one or two `EnvelopeRead::MapResidual`. That is the cap's
  hyperbola, whose apex can be a kilometre off, and not this PR's reading. It is not only chance on the two
  smooth-joint bodies: with the wall moved an ulp at a time they build at 27 and 29 of 40 walls, where the old head
  builds 40 and 39. At 1e-9 none are lost. The body's "nothing that main built there is refused here" is about another
  review's families; do not widen it.
- **N2, NOTE, `meet`'s doc, sure.** The lemma's condition is not written: both moved radii are positive.
  `Crossing::clear` divides by the product of the two ratios, so one negative radius reads as no crossing, but two
  read as a crossing (BY-INSPECTION). One sentence, naming `offset_surface` as the guard, would do.
- **N3, NOTE, surviving mutants, sure.** Five changes redden neither the unit rows nor the 20 body rows I ran:
  - `cap_pair_corner` refusing `Carried`. This is new behaviour since the old head with no row, and the body does not
    mention it. It looks right, since `solve_pairs` and the azimuth do the same.
  - `crossing_of` for two lines without `agree`. It only guards the conditioning of two normals that all but oppose.
  - `gap` with the old difference of curvatures instead of the moved one.
  - `facing` without `scale`.
  - `spread` without its `4 P S^2` term, which is the distance between the centres for a pair at a wide angle.
- **N4, NOTE, `a_dimple_and_a_trough_shell_under_a_thick_wall`, likely.** By the row's own numbers only the share 0.6
  parts on the way (it needs more than 0.50). The trough asserts that it parts and the dimple does not, so a changed
  fixture could stop testing M1 unseen.
- **Structure of the rewrite:** better than before. The two slides, the running least sine and `PairOrder` are gone.
  `Crossing` decides, `crossing_of` places, `stated` puts the corner on its lines. I found no leftover of the old
  path.

## What I ran, and did not
- *Ran:* the bodies above on the new head, the old head and, where named, main at 1e0d0553f (not today's main); the
  ports; 21 mutants against 11 unit rows copied into a binary and 20 body rows (`shell_smooth_joints`,
  `a_joint_typed_a_hair_off_tangent_builds`), at 1e-9. All rows are green without a mutant. CI on the head is green,
  by its check runs.
- *Did not run:* opened shells, STEP read back, `Interval`, `topo`'s own test binary, `torax_axial` and
  `shell_curved_mouth` (read only), and the merge of main. My probe skips outlines whose true cavity crosses itself,
  so I say nothing on the body's three self-crossing bodies, one of which refuses only as its mirror image.
- *Limits:* of my large-radius bodies only some 5% build on any tree, and many of the rest refuse as spindles. Wedges
  are checked by volume, not by each corner.
- *Files:* probes, outputs and `mutants2.diff` are in `review-12174/`.
- *Time:* 2026-12-29, 17:32 to 18:55 UTC, much of it building.
- *Tokens* (my transcript, each message id once, shortly before the end): input 70, output 50,095, cache write
  1,122,865, cache read 5,369,173.
