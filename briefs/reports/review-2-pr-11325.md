# SECOND REVIEW OF PR 11325
Frozen head c094458ded0, base main 1810063dd01. "Cover file" = `crates/geom-brep/src/props/quad/rotational/torus_cover.rs`.

**Verdict: NOT-MERGEABLE-AS-IS.** `rim_closes` itself is sound: nothing I built makes it answer true wrongly. The fault is what is done with a true answer when the region has two faces. The count then says Once whichever way the bits are, and a turned body passes tier 3 where main refuses it.

## Findings

1. **MAJOR, DEMONSTRATED (sure): a turned body passes tier 3 at all three eps.** Cover file, `told`, the closed-rim arm.

   | | right | turned |
   |---|---|---|
   | head, at 1e-9, 1e-6 and 1.37e-12 | Ok, 7.349843 | **Ok, 7.454563** |
   | main's rule on the same body, 1e-6 | SeamRegionCoverUnresolved | SeamRegionCoverUnresolved |

   - **The body**: the donut (1.5, 0.5) less the PR's coin at azimuth 1. Euler operators then move the two circles that its two torus faces share, and the solid stays the same. The lower circle ends at tube angle -1.2 on one side of the coin's rim and at -1.9 on the other. The upper one becomes one edge, the section of an upright cylinder (radius 1.65, axis moved 0.05).
   - **Why the other two checks are silent.** `pinch_corner_errors` (validate.rs) groups corners by point key, and staggered ends share none. `torus_rest_finding` (one_region.rs) says nothing where the closed form does not read the loops, as with a section edge.
   - **Main** cannot build the body: it refuses the coin's cut. I asked it with a build of main in which the count was let through while the body was being made, and main's own code answered afterwards.
   - **Reach**: hand-made. `finish` accepts the turned body, and it exports to STEP. STEP import refuses both files, right and turned, for reasons of its own. I know of no Boolean that makes it.
   - **Reproduce**: my branch, `review_turned_coin::a_turned_coin_with_a_section_between_its_faces_is_refused`, seen red at 1e-6.
   - **A mend to consider, by reading and not tried**: let a rim that closes give the count only for three faces or more. Turned, those claim the torus twice or more, so the count tells them apart. The keel that this PR is for has three. A coin would stay refused, as on main.

2. **MAJOR, DEMONSTRATED (sure): one check that is due to go is all that refuses a simpler turned body.** The same coin with both circles staggered and every edge a circle: right passes, and turned the only findings are two `TorusFaceOutsideItsLoops`. `work/scalar/a-torus-face-outside-its-loops-is-refused-until-the-at-rest-gate.md` plans to take that variant out. The PR body says that such a body is refused by that check **and** the pinch check. Row: `..._is_refused_by_one_check_alone`, passing.

3. **MINOR, DEMONSTRATED (sure): three arms of `rim_closes` are pinned by no row** (props.rs). With the "own way" arm dropped, `runs_along_whole` dropped, or an undecided pair taken as none shared, five sweep rows stay green at 1e-6: the keel, the small hole, the hole, the slot and the crumb. The coin row and the default eps were not run with mutants. There is no unit row for `rim_closes`. My `review_rim_rows` kills the first two mutants. The third survives my cases as well.

4. **MINOR, DEMONSTRATED (sure): `nearest` (cover file, `told`) is unpinned.** Dropping it leaves the 12 unit rows and the five sweep rows green.

5. **MINOR, BY-INSPECTION (sure): the two-face gap has no mark on the design page and no tracker row.** `crates/geom-brep/README.md` says that tier 3 and the measurement refuse any number but zero, with one *Not yet*, for regions that share no edge. The function's docs state the new gap, and the page does not. This falls away if finding 1 is mended by refusing.

6. **NOTE, BY-INSPECTION (sure): the raw measuring door needs no row of its own.** It is `topo::test_support::measure_unvalidated`, for tests only, and its doc says that it takes bodies that tier 3 has not passed. What a user can get wrong is finding 1: `mass_properties` takes a finished body, and the turned one finishes.

## Claims
1. **Falsified**, by finding 1.
2. **Held.** 30 rims made by hand, and about 3,000 random polygons run back with one corner moved by 0 to 10,000 eps, at all three eps: no wrong "closes". They include touching circles, near-coincident circles, partial cover, three and four edges on one curve, notches, spikes, pairs a fraction of eps apart, and pinwheels of faces round a real hole of 5 eps to 1 m. Not run: a spline edge in a hand-made rim.
3. **Held** where tried: offsets of 3 and 9 eps, and a box of 0.99 to 1.01 eps, all read false. An edge that does not read was not made; by reading it is false.
4. **Held.** One hole ends the question early: 70 ms for eight pockets, and 112 ms for a hand-made rim of 128 holes (opt 0). It is quadratic only where the rim closes: 0.6 s at 64 edges, 8.6 s at 256. Whole cuts were not timed against main.
5. **Held.** Both conflicts read against both parents: the areas are 11343's, and only the rim argument is added. `EnteredFaces::counted` and the closed form at a rounding scalar are untouched. 11343's rows pass at the three eps.
6. **Falsified**, by findings 1 and 2. The raw door's doc is right as it stands. The tracker says nothing.
7. **Held** on the sample: 60 generated specs on builds of both commits (36 at 1e-6, 24 at 1e-9). No turned body passes in either. In the 21 where neither build refused a cut by the count, tier 3 says the same of the right body, volume included. The count refuses a cut in 4 on head and in 39 on main.
8. **Partly settled.** The keeled donut at `Interval` with no width: right passes, turned is claimed twice. Boxed at `Sym` (eps/16, 1e-6 and 1e-3, on either radius) it does not build, for reasons of the cut or the revolve and not of the rim. So no whole body was read with a real width; hand-made squares at `Interval`, up to eps/100 wide, were.

Mutants, over the unit rows and the five sweep rows: `rim_closes` always true and zero as Once are red (the small-hole row; for the second, three unit rows too). Dropping "every face has a side" is red in one unit row. The rest are in findings 3 and 4.

## Style
Exercised: Q1 to Q7. Q8 only for the files listed under "Read".
- **Most important.** Cover file, docs of `torus_region_cover` (Q2, Q5): "the count does not tell which" discloses a hole and names no check that closes it. The PR body does name two, and both can be silent. This is the first review's finding 3 in a new place. Sure.
- props.rs, `rim_closes` (Q1): it walks the members' loops again for the edges that lead off them. `SeamRegion::boundary`, `region_edges` and `quad_lane`'s `across` each find the same set by the same mate test. Four spellings of one rule. Sure.
- props.rs, `rim_closes` (Q7): each pair is asked twice, once from either edge, and `runs_along_whole` then reads each edge again. Likely harmless at these sizes. Sure.
- a_torus_is_claimed_once.rs, the coin row (Q3): it checks `names(&found)[..2]` and that no finding is the count's, so it would stay green if the pinch findings went. That is the state of finding 2. Sure.
- Cover file, `told` (Q7): the closed-rim arm and the arm with no rim both ask whether the sum is one whole count, by two different tests (`round` against `ceil`/`floor`). Unsure whether that matters.

## Executed
- **Sweep rows, sent before: 99 of 99 runs pass.** All 33 rows of `a_torus_is_claimed_once`, `a_tube_over_a_box_leaves_no_reading_undecided` and `a_closed_rider_lying_in_a_face`, at the three eps, run from the test binary and not through nextest.
- `scripts/run-gates.sh` ran to its end with no failure that I saw in its log. `work.py lint` passes.
- The probes, builds and mutants above. Mutants were switched by an environment variable in one instrumented build of the head.

## Not executed
- The fast sets of `geom-brep`, `topo` and `sweep`; clippy; the other sweep suites that the first review ran.
- The generator at 1.37e-12: I stopped it with its queue unfinished.
- The two coin rows on my branch at the default eps and 1.37e-12 in their final form. The numbers there come from the probe that they were cut from.

## Read
In full: the diff, both briefs, the first review, the style lane, the PR body and both comments, the cover file. In part: props.rs, one_region.rs, validate.rs, curve_pair.rs, census/curved.rs, the geom-brep README. Not read: the first implementer's brief, which I did not find by the unit's name, and the rest of the ratified text.

## Deviations
- Disclosed: two faces across a closed rim are claimed once under either bit. Not better than main, by finding 1, and no follow-up is scheduled.
- Silent: none found beyond finding 5.

Branch: `scalar/review-2-a-torus-that-a-groove-only-touches` at 04d6df89f4, with `review_turned_coin.rs` and `review_rim_rows.rs`. The second needs `rim_closes` made public through `test_support`, which the branch does; as a unit row in `topo` it would not.
