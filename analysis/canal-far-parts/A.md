# Review of PR 12163 at c299c16d7ef89234d47a44f5d686031b69e17df1 (lane (lane))

## Verdict: APPROVE-WITH-FIXES

I found no unsound step in the arguments or in the reading, and no body that gets through and meets itself. Three things need fixing before merge:
- Sound fillets that built before are now refused near a fold. The PR does not say so.
- Several one-line faults in the reading leave every new row green.
- Nothing tests that `grow` passes the right pairs on to the reading.

## Findings

**1. MINOR (sure, DEMONSTRATED on a body): a sound fillet that built is now refused, and neither the PR nor the docs say so.**
`growth/apart.rs` `room`; `growth.rs`, the list under "A sound blend near its stop may be left undecided".
- **Body:** a pipe of radius 10 mm joined to a rod of radius 3 mm. The rod crosses at right angles, 7.2 mm off axis, and runs right through. ε is 1e-9.
- **Result:** `fillet_edges` at 13.8 mm builds with the new call skipped (7 faces). At this head it refuses `Ungrown/Undecided`, "proved 13.62 mm". At 13.4, 13.5, 13.6 and 13.7 mm it still builds.
- **It is sound:** my closed-form reading, which shares no code with the growth, has 0.12 mm of room before the fold at about that size. The fold itself is at 14.26 mm. So about the top 3 % of the sizes that fit are lost.
- **Cause:** both supports are convex, so `never` is true and only `room` runs. It spends its 60,000 cuts.

How near the largest size each pose is refused, in the growth alone:

| Pose | Refused now |
|---|---|
| The pose above | top 3 to 5 % |
| Two 45° cone cases, ball outside (rims 1 and 0.1 on a plate, narrowing toward the ball) | at 97 % of the largest and up, still fine at 90 %. The true room at the size it is shown to is about 3 % |
| Ring 25/5 with a rod of 2 along x | from 97 % of the largest; shown only to 91 % |
| Ring 25/5 with a rod of 2 along z | from 99.9 % |
| Rod 6 on pipe 10, 6 mm off axis | at 19.0 mm; 18.5 passes |
| Holes in shafts and plates, straight or leaned; a tapered hole | only the last 0.1 % or less, some never |
| Straight tees (rods 3 and 6 on axis, 3 at 5 mm off) | not seen |

- For an ordinary part this is rare, since the ball is several times the smaller rod.
- The bound in `bends_away_at_most` fixed the one witness that was noticed. The class is every pair where the fold room is small over a wide patch of (station, size).
- The PR body answers "did anything that built stop building?" only for the 0.1 mm hole ("The fillet builds again").
- It owes a line in that list in `growth.rs`, a *Not yet* beside the C8 bullet, and a tracker row (Q6).

**2. MINOR (sure, DEMONSTRATED): faults in the reading that no row catches.**
I planted 27 faults behind a switch in one build and ran the seven rows of `growth/apart.rs`. These ten left all seven green:

| Planted fault | Where |
|---|---|
| `room` keeps only one half after cutting stations | `room` |
| `room` keeps only one half after cutting sizes | `room` |
| the first round skips a cell with itself (`bits[i + 1..]`) | `far` |
| a stretch's two halves are never read against each other | `far` |
| `clear` ignores `joined`, so any two stretches whose paths turn little are cleared | `clear` |
| "square to the path" with a slack of 0.02 | `clear` |
| "between the contacts" with a slack of 0.5 | `clear` |
| `never` is true for every pair in `grow` | `growth.rs`, `grow` |
| pairs left to the reading are not read at all | `growth.rs`, `grown_ball` |
| the first layer, from size nothing, is not handed on | `growth.rs`, `ball` |

- The two `room` faults matter most. `room` is the premise of everything, and it is the only check run for the pairs that `never` settles.
- `a_band_that_folds_on_the_way_is_not_passed_over` uses a cell that folds all over, so either half shows the fold. A cell that folds at one end only would catch both.
- `two_stretches_are_one_run_only_where_the_path_joins_them` tests `joined`, but nothing tests that `clear` asks it.
- `the_kinds_settle_the_pairs_of_the_argument_alone` tests `never`, but nothing tests that `grow` passes its answer on.
- I did not run the integration suites against these faults. By inspection they cannot catch a dropped check, because no self-meeting growth is known for them to refuse.

The other 17 were caught, each by a row about that thing. Among them: a wrong pair in `never`; convex and concave swapped; only the first layer read; 2.05ρ for 2ρ; either sign of the contacts; the turning test dropped; the arc's inside ignored; the bound dropped; the cone's or the ring's bound wrong; the size told wrong; the call removed.

**3. NOTE (likely, BY INSPECTION): "asked last, so no other answer changes" misses one case.**
- `grown_ball` runs the reading when the *fold* is clear, but not only when the *chord* is.
- A growth whose contacts meet was handed on as `Ok`, and the caller told `ContactsMeet` with a margin (`sweep/src/blend/grown.rs`, `judged`). If the reading runs out there, the user is now told `Undecided`.
- I did not build a case. The chord could be tested beside the fold.

**4. NOTE (sure, DEMONSTRATED): the cost near a fold is higher than the PR's figures.**
- In an optimised build the check usually added 5 to 30 %.
- Near a fold it added 1 to 7 s on 0.3 to 3 s. Examples: 2.7 s to 10.0 s (refused), 0.55 s to 3.0 s (passes).
- In the test profile one refusal went from 10 s to 32 s.
- The body's "at most 0.8 s in any one test" is true of those tests and is no bound. It does disclose that giving up took 9 to 23 s.

**5. NOTE (sure): the diff also moves another unit.**
`work/canal/a-mugs-handle-cannot-be-filleted-where-it-meets-the-cup.md` goes from parked to dispatched on `canal/mug`. The body does not mention it.

## What became of each claim

**1. Where it would begin: HOLDS (on paper).**
- Fold-free sheets are locally one-to-one, so two stations cannot merge as they meet, and a first size exists and is reached. The page does not state this step.
- A point on a support is the contact of both balls, because the distance is 1-Lipschitz and zero there only at the contact. An arc's end is that case.
- Three arcs reduce to pairs. Tangency from the same side means one centre, hence one station.
- If the chain of cells went round twice, the same centre twice is cleared (distance nought), which does no harm.
- Paths that are not smooth are excluded by the growth's own proof, which I took as given. The premise is enough for each step.

**2. The three arguments: HOLD (on paper).**
- *Convex:* it needs only one point with both distances ≤ 0, which every edge gives. `α + β > 1` holds strictly inside the arc because the slopes are independent.
- *Concave:* holds. A cone's form `|q|cos − h·sin` is a norm plus a linear term, so it is convex outside and concave inside over all space, the apex and the far side among it.
- *Plane or sphere:* both arcs lie in one plane. The sheets part at rate `α + β − 1` each. Before that size the gap between them had one sign, while the two circles give the other. That is a contradiction, whatever the other support is, a torus on either side included.
- *Search for a counterexample:* my own tracer in Python (own distances, path, fold and pair test) followed 626 random closed edges over all mixes of kinds, from nothing to the stop, the fold or a size limit. It found no band meeting itself before its fold. This is a coarse search. An earlier version gave one hit, which I traced to its stepping past the growth's stop.

**3. The fold at every size: HOLDS.**
- `r/(R + r)` is right for a sphere, a cylinder, a ring from outside (`R` = minor) and a ring from inside beside its hole (`R` = major − minor). `None` is right for a cone from outside.
- It rises with the size and reads each interval once, so an enclosed size is safe, and clamping a sound enclosure with it is sound.
- Layers share their end sizes, the first starts at nought, and the last is cut at the size asked for. All spans of the closed chain are read.

**4. The reading: HOLDS (by inspection; its limits are in finding 2).**
- Both boxes use the same size range and are halved together. A refused enclosure never clears anything.
- The right-angle rule is true of a space curve: the chord against a tangent is the integral of positive products. It holds through either join, so pieces that meet at both ends are fine. The chain closes only with three cells or more.
- The first round includes each cell with itself.

**5. What is answered.** The size and place told are true. Refusals, cost and order are findings 1, 3 and 4. In 24 poses made for the reading itself (cylinder in with cylinder out, cones, rings, near-tangent holes), `far` gave up on nothing I saw away from a fold.

**6. What it does not cover: CONFIRMED (by inspection).**
- The carve takes only a closed fillet run over planes, cylinders and spheres (`told`, `carved`). `Region` comes only from `grown_ball`, so no carve on main skips the check. Open runs and chamfers refuse.
- A growth that folds is handed on unread, but `judged` refuses it.
- The chamfer witness checks out on paper: the rim runs along z at (±8, −6, 0), and the feet meet at (0, −6, 0).

**7. The tests.** See finding 2.

## Deviations from the spec
- "Both witnesses pass, or it is shown for every pair" became an argument for most pairs and a reading for the rest. That is better than the letter, and reported.
- Chamfers and open edges are left out. Both are reported and filed.
- The refusals near a fold are neither reported nor filed (finding 1).

## Style

Questions exercised: Q1 to Q8.

- **Idiom and structure: 4/5.** The files are small and named by what they show, with one call site. Points are lost for the repeats below.
- **Test quality: 3/5.** 17 of 27 faults were caught, with good hand-made fixtures. The gaps are in the premise and in the wiring.
- **Doc and comment honesty: 4/5.** The argument is correct and says what it leaves out. The near-fold limit is missing.

The two that matter most come first.

1. *(sure, Q4/Q5)* `growth.rs`, "A sound blend near its stop may be left undecided", lists what is given up and how near. This PR adds a new way to be undecided, near a **fold**, and the list does not have it.
2. *(likely, Q1)* The room before the fold now has two readings: `read::ball` (`1 − size·bend`, at the last size, without the kind's bound) and `apart::turned` (all sizes, with it). They share `most_over_the_arc` but not the bound, so they can disagree at the last size, and `Growth::fold` is the looser. The two already part in finding 1.
3. *(sure, Q1)* `apart::halves` and `region::halved` are the same function in sibling files. They differ only in what a range that cannot be cut gives back.
4. *(sure, Q1)* `of_itself` spells out `(rho + radii).clamped_to(0, MAX)`, which is `Region::radii`.
5. *(sure)* One line of the module page of `apart.rs` ("On a support `p` would be the contact…") was not wrapped after an edit and runs past 100 columns.
6. *(likely, Q2)* The page can be followed, but two steps are too short. "They had crossed" for the plane and sphere is the crux, and it does not say why the two circles contradict the sheets' order. "Take the first size" does not say why there is one.
7. *(unsure, Q7)* `Run.never` is a bare flag that `flat.rs`'s test fixture must also set, though a flat never reads it. `never` beside `known` in `of_itself` is two names for one thing.
8. *(unsure, Q7)* `room` cuts whichever of station and size is wider in metres, and not whichever narrows the reading. That may be why it runs out in finding 1.
9. *(likely, Q5)* The geom-brep README says "by an argument from their distances alone". The plane and sphere case also uses how the arcs move as the size grows.

## What using it showed about its scope
The check is right and cheap for ordinary fillets. In every pose I tried, the refusals came from the premise (`room`) and not from the far-parts reading. So the fold on the way is where more work would pay.

## Not checked
- ε other than 1e-9. Enclosed (interval) supports and sizes were checked by reading only.
- The existing suites, including the integration rows and the crossing-cylinder tests the body quotes. I did not re-run them.
- Whether `grow` answers `Ok` for the chamfer witness at 8.5, 9 and 11 mm.
- The author's timings.
- Volume, tiers and meshing of the bodies I built.
- C2, C7, C9, O2 and the DESIGN clauses were not read closely against the change.

## Runs
- **Hosted, at c299c16d7ef:** 22 checks, all skipped but `gate ok`, `merge ref` and `change filter`. The PR is a draft, so **no test has run on CI**, and the green gate says nothing of the tests. The verdict rests on the runs in the body until CI runs.
- **Mine, at the same commit:**
  - `cargo test -p geom-brep --lib growth::` gave 12 of 12 at 1e-9. The body says 14 of 14 for "the new tests and the growth's other unit tests"; my filter may miss two.
  - The fault runs, the pose tables and the fillets were run on that commit plus my probe patch.

Probes: `(scratch)/probes.patch` (the fault switch, the pose tables, and an example that builds the body of finding 1), with `oracle.py` and `tee.py` beside it. My target directory is deleted. Nothing was pushed or posted, and I saw no other review.
