# REVIEW OF PR 11325
Frozen head b50336c16f36, merge base 6761066bee0. Cover file below = crates/geom-brep/src/props/quad/rotational/torus_cover.rs. Suite file = crates/sweep/tests/a_torus_is_claimed_once.rs.

**Verdict: NOT-MERGEABLE-AS-IS.** The mend is right for a gap that is truly empty, but it reads "too small a mean width" as "empty". A turned body with real holes then passes tier 3 with a wrong volume.

## Findings

1. **MAJOR, DEMONSTRATED (sure): a turned body passes tier 3 in silence.** Cover file:297-299.
   - Body (R 1.5, r 0.5, eps 1e-6): the donut less a full keel whose apex touches at tube angle pi. The two torus faces beside the bottom circle are made one, which leaves two. Two blind round rods of 0.5 mm radius cut the top circle that the two still share. Then each wrap edge is killed.
   - Bits right: tier 3 Ok, volume 7.2664188. Turned: tier 3 Ok, volume 7.5379878. The same at radii 0.2 and 1 mm, and with the second rod at another azimuth.
   - Cause: 2A/P of the holes over the whole rim is under eps, so it reads Zero, and the count answers 1 where it is 2.
   - Why nothing else speaks: there is no seam; no loop passes a vertex twice; no loop is contractible; the faces share two arcs, so they are not mergeable.
   - **Merge base:** the turned body does not pass there because it cannot be made. Main refuses the first cut, the keel (SeamRegionCoverUnresolved). I could not put the finished turned body to main's tier 3. By reading, main's `told` takes Zero for undecided.
   - **Reach:** the seams were removed in a test, by `Construct::kemr`, and the faces merged by `kef` + `join_edges`. I know of no Boolean or import that makes this body. With seams left in, every turned body I tried was refused.
   - Reproduce: on my branch, CAD_TOLERANCE_EPS=1e-6, PROBE="keel:3.141592653589793,merge:-0.5,top:0.0005:1.5:0,top:0.0005:-1.5:0,noseam", `sweep::all review_probe::probe`.

2. **MAJOR, DEMONSTRATED (sure): the count is wrong for ordinary seamed bodies too, and only another check saves them.** Cover file:297.
   - Coin at azimuth pi with a 0.5 mm rod through the tube at (x 1.5, z 0), eps 1e-6: two faces, two real holes. Turned, the census says Once, the seam check is silent, and PinchCornerCrossed is the only kind of finding.
   - The raw measuring door, which runs no pinch check, answers 7.4545640 (right body: 7.3498426). Main refuses the sound body.
   - Three faces (keel at pi, then a 0.5 mm rod at 1.3, 0.1): turned says `times: 2`, where the count is 3. Still refused.
   - This departs from crates/geom-brep/README.md:1100 ("tier 3 and the measurement refuse any number but zero").

3. **MAJOR, DEMONSTRATED (sure): the doc and the PR body name the wrong safeguard.** Cover file:125-132.
   - "Check 6 refuses it by [its seam]" is false for the bodies this PR newly admits. Coin at azimuth pi or 1, turned: TorusFaceOutsideItsLoops and PinchCornerCrossed, no CurvedSenseInverted. The first is a limit that is due to be lifted (work/scalar/a-torus-face-outside-its-loops-is-refused-until-the-at-rest-gate.md).
   - "One stored without its seam is not measured today" is false once a rod's edge sends the face to the quadrature lane (finding 1).

4. **MINOR, DEMONSTRATED (sure): the two-face row does not test the change.** Suite file:856, `two_torus_faces_that_close_across_a_rim_are_told_by_their_seams`. My probe's keel at pi/2 and coin at azimuth 0 are the row's two bodies, and both read the same on main, right and turned. Likely cause: each cutter touches an edge that is already there, so no rim is split. A coin at azimuth pi does reach the new arm.

5. **MINOR, DEMONSTRATED (sure): a unit row pins the wrong answer.** Cover file:466, `faces_that_meet_across_their_boundary_are_the_whole_torus`, asserts Once both ways for a gap or overlap of 0.1 thin(). With a real gap, the turned claim is twice; with a real overlap, the right one is.

6. **MINOR, DEMONSTRATED (sure): `a_keeled_torus_with_a_hole_is_claimed_once` (suite file:842) is red at eps 1e-6**, as you said. It dies in the second cut, at suite file:57: Escalated PierceCurvature, margin 2.87e-6 in a band of 1e-6 to 1e-5. The count is not what fails.

7. **NOTE, DEMONSTRATED (sure): `count >= 1.0` (cover file:298) is unpinned.** Dropping it leaves all 11 unit rows green. It is probably unreachable, since every claim in the sum is positive.

8. **NOTE, DEMONSTRATED (sure): sound bodies are still refused in band.** Coin at pi with a 1 mm rod, eps 1e-6: SeamRegionCoverUnresolved. The PR discloses in-band refusals.

For the mend: Zero has to mean "no gap", which a mean width over all the rim cannot show. Whether each rim edge has a twin that it coincides with is a question of distance; so is metering each boundary cycle over its own length. I tried neither.

## Claims
1. **Falsified**, by finding 1, for a body with its seams removed. Not falsified for seamed bodies: every one I built was refused when turned.
2. **Falsified**, by findings 1 and 2. An overlap was tried on no body; the PR's own unit row shows it reads Once.
3. **Falsified** as worded, by finding 3.
4. Held at unit level: `a_face_left_out_leaves_a_closed_cover_undecided` goes red without the guard. No body tried.
5. Held, by reading `told` and by a mutant.
6. Held, by reading only: `sphere_region_cover` (crates/geom-brep/src/props/curved.rs:6286) walks the boundary and measures against half-spheres, so it has neither the fault nor the opening. No sphere body run.
7. Held on the six suites below. **Not reached:** the rest of the donut rows.
8. Zero undecided, Zero as +1, Zero with no guard, guard dropped, in band as zero, and a face's own Zero as a claim: all red. `count >= 1.0` dropped: green. "Zero as Some negative" and "guard dropped" fail the same one row.
9. The old sliver was not in band: 5 eps over a 20 m rim is a width of 0.5 eps, which is Zero. At 60 eps it is 6 eps over 20 m and 4 eps over 30 m, both in band. The row holds its name now.

## Style
Exercised: Q2, Q3, Q4, Q5, Q6, Q7. Not exercised: Q1 (no search for copies), Q8 beyond the files listed below.
- **Most important.** Cover file:125-132 (Q2, Q5): eight lines of doc argue that another check covers what this one lets through, and nothing enforces it. It is wrong in two places. Sure.
- Suite file:856 (Q3): the row cannot go red from this change. Sure.
- crates/geom-brep/src/props/mod.rs:718 (Q4): still says "faces or a gap too thin to have a side" are undecided. validate.rs:1877 was updated and this was not. Sure.
- Cover file, `told` (Q7): Zero means "whole tori" for the region and "no side" for a face, through one closure. Easy to misread. Likely.
- README.md:1100 (Q4): the new rule for a region with no gap is not on the design page. Unsure whether it should be.

## Executed
- Six sweep suites, slow rows included, by nextest: a_torus_is_claimed_once, a_closed_rider_lying_in_a_face, seam_region_cover_census, the_door_reads_seam_regions_as_tier_3_does, one_region_rows, mate7a_torus_rest.
  - Head: default 70/70; 1e-6 69/70 (finding 6); 1.37e-12 70/70.
  - Base: default 66/67; 1e-6 66/67. The one failure is the row this PR mends. Base at 1.37e-12 was stopped unfinished.
- The 11 torus_cover unit rows at all three eps on head: green. Seven mutants, at the default eps.
- Probe bodies: keels, coins, rods and square rods, with every subset of torus bits and fully turned. Most runs started the test binary directly, not through nextest, so that an edited probe did not force a rebuild. Holed bodies mostly at 1e-6, since round rods this small do not build at 1e-9. None at 1.37e-12.

## Not executed
- **My pinned row `review_probe::two_turned_bands_with_small_holes_are_refused` is NOT SEEN RED YET.** I stopped before it compiled in its final form. The numbers in finding 1 come from an earlier form of the same probe.
- Mutants against the sweep rows; geom-brep beyond torus_cover; any topo or step-import suite; an imported body.

## Read
In full: the diff, the row, both briefs, the style lane, the cover file. In part: the PR body, the mean-width row, props.rs (seam regions), validate.rs (check 6, pinch corners), one_region.rs, curved.rs (is_rest_of_torus, sphere_region_cover), the geom-brep README. Not read: the implementer's brief, the rest of the ratified text.

## Deviations
- Disclosed: loosening a refusal that PR 11092 stated on purpose. Not better as it stands (findings 1 and 2).
- Silent: none found beyond findings 3 and 4.

Branch: scalar/review-a-torus-that-a-groove-only-touches at db57083dcc, holding crates/sweep/tests/review_probe.rs and its line in all.rs.
