# Review of PR 10724: a screw wall cut square to its axis keeps its screw

Head `3d8265854cbe522951f789c4026918e13dc768f3`, base `58cbc227c867f8d37870fa34e49b9fba4d33c839`.
Probes: branch `newverbs/review-cut-qzkvhm-probes`, `crates/sweep/tests/review_cut_probes.rs`
and `review_timing.rs`. Nothing of the other reviewer's was read or glimpsed.

## Verdict: NOT-MERGEABLE-AS-IS

No wrong body came back in over 300 operations, and `screw_stand` gave no false answer in
150,000 readings. Two things stop the merge:

- the unit's own headline case, a bar less a die, refuses at ordinary round heights (MAJOR 1);
- all seven of the unit's tests that I ran are red at ε = 1e-6, one of the three ε that CI runs
  this file at (MAJOR 2).

No hosted run of the suites exists on this head: its only check is `merge ref`, concluded
`failure`. The PR body calls itself work in progress.

## Findings

### MAJOR

**1. A second square cut of a cut thread refuses at round heights.**
`crates/sweep/tests/screw_walls_cut_square.rs:210` (the fixture that hides it). DEMONSTRATED.

- A bar less a die, the unit's own third body, 2 turns, M6 x 1, crest start 0.37 P:
  `BooleanError::SplineCrossingUnsettled` where the die's thread starts 1, 0.5 or 0.125 turns
  below the bar's end. It refuses in the leaning pose and upright at z = 0.25; at 0.125 turns
  it refuses upright at the origin too. 9 of 18 refused, the other 9 right
  (`probe_bar_less_die_round`).
- A tapped plate cut again by a slab: refused where a slab plane stands 1.0, 1.25 or 1.5 turns
  above the thread's start, and at 1.5 turns + 1e-11 m. Right at 1.0625, 1.2 and 14 random
  heights (`probe_second_cut_grid`, `probe_second_cut_prevalence`).
- It is the height along the axis that matters: the same scene at z = 0 passes, and shifts in
  x and y alone pass. A move is not the cause: the body built in place refuses the same way
  (`probe_moved_then_cut`).
- First cuts at the same heights pass (45 of 45, `probe_cut_at_a_knot`).
- The refusal is typed and no body is wrong. Its recourse ("move the parts so that edge crosses
  the face cleanly") does not fit: the crossing is clean.
- The unit's fixtures start the thread 0.6 P past the blank and the ring 0.3 P past it, so no
  test puts a second cut on a round part of a turn. `("whole turns", …)` at line 299 is a first
  cut, upright at the origin.
- I did not find the cause. The v knots of a wall are evenly spaced within a turn, which fits a
  crossing that lands on a knot, but 0.25 turns passed in one probe and 1.25 failed in another,
  so that is unproved.

**2. The unit's tests are red at ε = 1e-6.**
`crates/sweep/tests/screw_walls_cut_square.rs:177`, `:414`, `:483`. DEMONSTRATED, on a debug
binary whose only changes to the test file are visibility.

- `CAD_TOLERANCE_EPS=1e-6`: 0 of 7 pass (the four 20-turn tests not run).
- Five fail in `stands` at line 177 with `CensusEscalated` (`PairWalkRead::PairGap`,
  `MeetRead::Window`, margins of 6 to 9 µm in a band of 1 to 10 µm), among them
  `a_block_just_past_the_end_takes_nothing`, whose block is 14 µm past the end (line 374).
- `what_is_not_cut_square_is_refused` (line 414): a bore at the crest escalates
  (`ScrewStandRead::Room`) where the test wants `CurvedPairUnsupported`.
- `a_wall_stands_to_a_surface_as_its_section_says` (line 483): `hi - lo <= 1e-3 * end` is a
  constant that does not scale with ε.
- Three of the seven are in the default set, and `ci.yml`'s extra ε row runs the rows of test
  files that a diff changes at 1e-6, so the PR's own CI goes red once it runs.
- At ε = 1.37e-12: 6 of 7 pass. `a_plane_cuts_a_wall_at_any_height` was killed for lack of
  memory twice on this 15 GB box, the second time with only one sibling test beside it. I did
  not find which of its rows grows, so whether it passes there is not known.

### MINOR

**3. The dismissal of an edge cannot be shown wrong by any test.**
`crates/topo/src/boolean/reduce.rs:4762`. DEMONSTRATED (mutants m7, m8).

- "Dismiss every edge against a screw's wall" survives all seven tests.
- "Never dismiss" passes four, and the other three did not end in 25 minutes.
- By the gate's own rule an edge that could cross a wall lies on a face that `Crosses`, which
  the gate refuses, so in every pair served today the dismissal's answer is always "clear". The
  unit that lets a coaxial cylinder cross inherits a dismissal with no test.

**4. What keeps a statement on its own wall is not pinned.**
`crates/topo/src/boolean/ops.rs:3984`, `crates/topo/src/chord_join.rs:3481`. DEMONSTRATED
(mutants m9, m12).

- `home` matching the first screw side whatever its content survives all seven tests.
- The chord's snap of a site to its row's end, switched off, survives all seven.
- I found no statement kept on a wrong wall: the door that restates one certifies it, and
  "no restating" (m10) is caught by four tests.

**5. Long cut threads are never put through the census, and it refuses them.**
`crates/sweep/tests/screw_walls_cut_square.rs:264`. DEMONSTRATED.

- The 20-turn tests check with `holds` (validation and mass), not `stands` (census and mesh).
- `validate_pseudomanifold` refuses every tapped plate and die of 10, 20 and 40 turns
  (`CensusUnsupported … Meeting(MeetUnread(Unsettled(Exhausted)))`), and passes at 5.
- The cause is the base's: an uncut thread of 11.2 turns refuses the same way. The unit's part
  is that its doc line says the bodies are "cut and hold what they should" and does not say
  that the census is left out.

**6. The census of a two-piece result did not end.**
`crates/topo/src/census.rs` (`backstop_instance_containment`). DEMONSTRATED, debug only.

- A tapped plate less a slab leaves two solids. Their volume and mesh are right.
  `validate_pseudomanifold` then ran over 17 CPU minutes without ending; every sample of its
  stack was in `solid_contain::cast_ray` → `geom_brep::curve_face::line_patch`.
- I did not time it in release, or check whether it is reported as a general route.

**7. The refusal's way through is wrong for some partners and vague for a bar.**
`crates/topo/src/boolean/mod.rs:7031`. DEMONSTRATED.

- Two screws (side by side, end to end, or one thread and itself) are told to "turn or trim the
  other part so that its flat faces at the thread are square to the axis". The other face is a
  spline. A cone, sphere and torus take the same sentence (by inspection).
- "A little wider than the thread's crest": a bar 1 µm wider refuses, 2 µm wider cuts. The
  wall's certified radii are loose by 0.6 to 1.5 µm, and the message gives no number.

### NOTE

- **Radii.** `ScrewNet::radii` holds every sampled wall and is loose by up to 5e-4 of the
  radius. `crates/geom/src/surfaces/screw_fit.rs:1435` allows 1%.
- **The end's band.** A plane between ε and 10ε of a wall's end refuses typed
  (`Escalated`, `ScrewStand`), as the test says. Plates 12 and 30 nm thick cut, and mass then
  refuses to measure them, typed.
- **Not served, typed:** two threads 0.1 mm apart (1 mm apart joins); two threads flush end to
  end; the tap put back in its hole. A thin bar through a tapped hole and a block 10 µm beside a
  thread give a body whose census is undecidable.
- **Base's:** the census on threads of about 10 turns or more (finding 5).
- **Hosted CI:** nothing ran the suites on this head. I did not check the dispatcher's 11 and
  12 older failures.
- **My probe:** one "heights leave [0, rise]" line at 600 m from the origin is my own rounding
  (2.5e-13 against a slack of 2.0e-13), and no finding.

## The claims

| # | Claim | Result | Evidence |
|---|---|---|---|
| 1 | `screw_stand` is right where it answers | held | Derived both arms by hand. 75,000 readings at each of ε 1e-9 and 1e-6 over 25 walls (both hands, leaning, 500 m off, arcs, a spring): 0 false clear, 0 row off its plane by more than 2.2ε, 0 square plane clear by 15ε read as crossing. At 1.37e-12 not reached: my walls do not certify there |
| 2 | The section is the one row, and the certificate proves it | held | The climb bound proves one crossing a column. A row shifted by 2e-4 of the chart (m4) is refused by the certificate, 5 tests red. Limbs switched off (m5, m6) are caught by `geom-brep`'s unit test. The row was compared with the fit's own evaluation only |
| 3 | The chord's statement and what keeps it | held, thinly tested | The run-back is right (`at0` kept, `rate` negated, since the carrier's parameter is negated), so the rewritten topo test is right; m13 goes red in 4 tests. Findings 4 |
| 4 | A wall is never given up or invented | broken in part | Second cut: MAJOR 1. Mirror (3 planes), translation, STEP (4 B-spline surfaces), mesh and mass are right. Census: findings 5, 6 |
| 5 | No wrong body | held | Over 300 operations, each right or typed. Mass enclosures hold the analytic volume; a mesh at 2 µm chord agrees to 7e-6 (tap) and 2e-5 (bar less die) |
| 6 | Refusals are typed, true, and the way through works | held, but finding 7 | Slanted, parallel, crest and root bores, two screws all refuse typed with no general route |
| 7 | An edge is dismissed only when out of reach | held by argument | Sound where `Clear` is. Not falsifiable by a test today (finding 3) |
| 8 | Nothing changed for other walls | held, by inspection | Every touched shared path returns early or reads `None` for a wall that is no screw's. Not run |
| 9 | The times are real | held | Below. No stage grows faster than the turns from 20 to 40 |
| 10 | The structure will bear what comes next | held, with notes | One function, read by the gate, the section, the chord and the dismissal. See Style 1, 2, 9 |
| 11 | The tests can fail | in part | 14 mutants: 7 caught by the unit's tests, 2 only by `geom-brep`'s, 3 survive (m7, m9, m12), 2 survive in part (m8, m14) |

### Mutants

Seven tests of `screw_walls_cut_square` (all but the 20-turn four), debug.

| | Mutant | Result |
|---|---|---|
| m1 | a plane's clearance ignores its lean | caught, by the direct test only |
| m2 | a bore between root and crest reads clear | caught, by the refusal test only |
| m3 | any lean reads square | caught, 2 tests |
| m4 | the row shifted by 2e-4 | caught, 5 tests |
| m5 | the on-both limb off | survives here; caught in `geom-brep` |
| m6 | the climb limb off | survives here; caught in `geom-brep` |
| m7 | every edge dismissed | **survives** |
| m8 | no edge dismissed | 4 pass, 3 did not end in 25 min |
| m9 | a statement homed on any screw side | **survives** |
| m10 | a moved statement not restated | caught, 4 tests |
| m11 | the rows near a point emptied | caught, by the direct test only |
| m12 | no snap to the row's end | **survives** |
| m13 | the run-back keeps its rate | caught, 4 tests |
| m14 | a point near a wall reads off it | 1 red, 1 ok, the rest unfinished when I stopped it at 10 min |

### Times

Release (the workspace's, with debug assertions), test features, 4 cores, alone, best of 2, seconds.

| Turns | Body | Cut | Validate | Mass | Census | Mesh |
|---|---|---|---|---|---|---|
| 5 | tap | 0.19 | 0.03 | 0.002 | 0.28 | 0.09 |
| 10 | tap | 0.32 | 0.05 | 0.002 | 0.49 (refuses) | 0.17 |
| 20 | tap | 0.79 | 0.25 | 0.003 | 1.29 (refuses) | 0.34 |
| 40 | tap | 1.28 | 0.32 | 0.003 | 2.02 (refuses) | 0.70 |
| 5 | die | 0.38 | 0.19 | 0.002 | 0.47 | 0.10 |
| 10 | die | 0.63 | 0.33 | 0.002 | 0.77 (refuses) | 0.16 |
| 20 | die | 0.96 | 0.43 | 0.003 | 1.37 (refuses) | 0.35 |
| 40 | die | 1.39 | 0.46 | 0.003 | 2.11 (refuses) | 0.69 |

The PR's 1.14 and 0.36 s (tap) and 1.36 and 0.61 s (die) at 20 turns stand: on this box, in
release, the same bodies take 0.79 and 0.25 s, and 0.96 and 0.43 s (validation as the finish).
The tap's cut grows 2.5 times from 10 to 20 turns and 1.6 times from 20 to 40. Volumes at 40 turns are right to 6e-10 (tap) and 1.7e-9 (die).

## Deviations from the design or the row

- **Disclosed:** the cut targets (0.9 s and 1.2 s) are missed at 1.14 and 1.36 s; the PR body
  lists speed as work in progress.
- **Disclosed and filed:** a face in the corner of the thread's box, the split's own gate, a
  coaxial cylinder or cone.
- **SILENT:** the 20-turn tests leave out the census and the mesh (finding 5).
- **SILENT:** no second cut is tested at a round height (MAJOR 1).
- **In the row, not in the PR body:** `reduce.rs:616` replaces "`Approx` is absent by DECISION
  … until a rule … is ratified" with "admitted by the pair". The row rests it on C5 ("a
  question about geometry reads the fit"). I did not trace who made the old decision.

## Scores

- **Idiom and structure: 4.** One reading with four readers, a certificate that proves the row
  off control points, typed refusals throughout.
- **Test quality: 2.** Fixtures avoid the heights that break the headline case; three guards
  have no test that can go red; the file is red at one of CI's three ε.
- **Honesty of docs and comments: 3.** The pages and *Not yet* lists are true. The 20-turn
  tests' doc, the timing rows and the refusal's recourse say more than is so.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The three that matter most are 1, 3 and 5.

1. **`Crosses` is two answers.** `crates/geom-brep/src/screw_stand.rs:53`, `:154`, `:199`. It
   means both "these do cross" and "the radii cannot say". The gate turns both into a refusal
   whose text says "may meet", and the next unit has to split it. Probably one of several: the
   `None` of a net that does not read as a screw's also becomes `Crosses` (line 77). *sure*
2. **Each reader asks again, with its own band.** `reduce.rs:796`, `:4777`,
   `chord_join.rs:3472`, `spline_implicit.rs:784`. Nothing carries the gate's answer to the
   section or the chord, so the four can disagree at a margin. They would refuse typed, but
   "asked in one place" is one function and four askings. *likely*
3. **The fixture's constants do the tests' work.** `screw_walls_cut_square.rs:210`. `0.6 * P`
   and `0.3 * P` keep every second cut off a round part of a turn. Elsewhere I would look at
   `(0.1 * P, 1.0)` as the only crest start outside the 24-angle tests. *sure*
4. **Four identical timings.** `.config/nextest.toml:3147-3150`. `59.0 s` four times reads as
   one number copied. The header says "a quarter of the angles timed for the four". *likely*
5. **A measured claim with no register.** The PR body's four times have nothing that goes red
   when they stop being true, and no file under `work/` takes them again. *sure*
6. **A needless clone on a hot path.** `screw_stand.rs:75`. The net is cloned on every call and
   then only borrowed. The gate also clones both surfaces for each pair (`reduce.rs:796`).
   *sure*
7. **A recourse written for one kind and given to six.** `boolean/mod.rs:7024-7032`. The match
   lists every kind so that it stays exhaustive, and gives all but the cylinder the plane's
   sentence. *sure*
8. **One subject string for three questions.** `refusal_routes.rs:68`, and the comment at the
   `Ending::Lever` that admits it. A user told "square, at an end, or clearly off it, or clear"
   cannot tell which of the three was in band. *likely*
9. **The end of a row is read and dropped.** `chord_join.rs:3473` matches `Row { v, .. }` and
   then finds the end again by distance (`row_end`). The stand already knew it. *unsure*
10. **A guess with magic numbers.** `spline_region.rs:287`. Eight samples and 48 golden steps,
    unexplained, though its reader does check the answer. *unsure*
11. **A test bound that would pass a much worse thing.** `screw_fit.rs:1435`. 1% of the radius
    is 30 µm, 20 times what the radii are loose by. *likely*
12. **`assert_eq!(walls, 4)`.** `screw_walls_cut_square.rs:144`. It holds for these bodies and
    says nothing of which four. `states_its_walls` does the real work. *unsure*
13. **A comment that argues a design call.** `reduce.rs:616-623`. Nine lines defend letting
    `Approx` in, where the old nine defended keeping it out. *unsure*
14. **`screw_statement` is long for what it decides**, and its two arms repeat the "same slot,
    stands; other slot, moved" shape. `ops.rs:3967-4028`. *unsure*

## What I ran, and did not

Ran:

- `probe_stand_against_samples` at ε 1e-9 and 1e-6: 75,000 readings each.
- `probe_awkward_heights`: 90 taps. 59 right, 23 refused typed (22 in the end's band, 1 a
  vertex in band), 8 thin plates not built or not measured.
- `probe_results_taken_on`, `probe_moved_then_cut`, `probe_second_cut_prevalence` (25),
  `probe_second_cut_grid` (70 over two runs), `probe_cut_at_a_knot` (45), `probe_bar_less_die_round` (18),
  `probe_refusals` (29), `probe_how_little` (22), `probe_fine_mesh` (6 bodies, 3 M triangles each).
- 14 mutants against 7 tests; `geom-brep`'s `square_row` unit tests under 3 of them.
- The unit's 7 fast tests at ε 1e-9 (green), 1e-6 (red) and 1.37e-12 (6 green, 1 killed for memory).
- `review_times` in release at 5, 10, 20 and 40 turns.

Did not run:

- the four 20-turn tests, under any mutant or ε;
- the `topo`, `geom` and `geom-brep` suites, or anything on the base;
- a cone, a sphere or a torus against a thread (read only);
- STEP import, a rotation, a copy beyond `clone`;
- a comparison of the row with a curve from code outside the kernel.

## Times

Started 07:17 UTC, reported 09:00 UTC, 2026-12-26. No time lost to a queue: the build slot
was only ever held by my own builds.
