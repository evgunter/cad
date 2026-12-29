# Review (this reviewer) of PR 11556 at 45a372aef0

## Verdict: NOT-MERGEABLE-AS-IS

There is one silent unrecorded touch that main reports as undecided (finding 1). It falsifies the central step of the soundness argument. I found no silent overlap deeper than the band. Everything else is fixable in passing, except the regression in finding 2, whose size is understated.

The three that matter most are 1, 2 and 3.

## Findings

**1. MAJOR, DEMONSTRATED, sure. A touch away from the seat goes silent where a wall leaves the seat's plane tangentially (a round or a fillet).**

Where: `crates/topo/src/census/seat_between.rs`, module head ("on `P` itself they meet in cells of their boundaries alone … The passes over vertices and edges ask for every such touch"). The same claim is in `crates/topo/README.md`, "Two walls with a seat between them".

- **Scene** (`near4.py`):
  - The puck has a flat bottom of radius 1, then a round of R = 0.5 tangent to that flat.
  - It rests on a square-edged plate. The plate has a notch, so the only seat is at y < -0.8.
  - One side of the notch comes back to pass the flat's rim at distance g, about 0.8 from the seat.
- **Result.** The plate's edge lies under the *interior* of the round, within g²/2R of it.

| | plate edge to round | head | main's behaviour (`X_FAULT=noseat`) |
|---|---|---|---|
| seat exact, g = 0.5·√ε | +0.25 ε | QUIET, only the seat on record | LOUD, 5 findings |
| seat 0.5 ε in, same g | -0.25 ε (inside the puck) | QUIET, only the seat on record | LOUD, 5 findings |

- Head gives this at all three tolerances, as drawn and turned. I ran the main comparison for this scene at 1e-9 and 1e-6.
- g is far wider than the band: 5e-4 at ε 1e-6, 1.6e-5 at 1e-9, 5.9e-7 at 1.37e-12.
- At 1e-6 the same holds for g = 1e-3, where the edge is 1 ε off, and for two rounds against each other (`near3.py`).
- **Why.** `stands_over` shows only that a point near `P` is joined to a boundary touch by a way on the wall. On a wall that leaves `P` tangentially, that way is about √(2Rz) long. What the two walls share is then edge × interior, or interior × interior, and no sweep asks for either.
- **Bounds.** The "no overlap deeper than 2z" half of the argument holds. The touch is not in the seat's own neighbourhood, because it is disconnected from the seat. By the README's own words, "elsewhere it is decided by itself".
- No row covers a wall tangent to the seat's plane.

**2. MAJOR, DEMONSTRATED, sure. What gets worse is understated: the PR's own headline scene is one of the tools whose cut is now refused.**

The body says "One cut that main builds is refused". I compared 18 tool pairs × 5 block poses × cut and union (`cuts.py`), head against main's behaviour through the fault switches.

- 15 cuts that main builds are refused at head, all `tool_fuse_refused`. No union that main builds is refused.
- They come from 7 of the 18 pairs:
  - two like plates with four rounded corners
  - a rounded plate on a square one of the same size
  - one corner rounded on a square plate
  - one corner rounded on both
  - a slot-shaped key across a bar
  - a half disc flush on a bar
  - a post tangent inside an edge
- Each of the 7 is refused with the block wholly below the seat, and also wholly above it. The post is refused with the block beside it as well.
- These are ordinary shapes. In the three poses I tried one part at a time, the cuts built, so the workaround exists. The refusal says only to move the geometry.
- In the other direction, 12 cuts that main refuses now build. I measured the volumes of 7 of them. They came out the same with the parts taken together or one at a time, apart from one that refuses one at a time (`disc on disc inner tangent`, block beside).
- `a-cut-by-two-parts-at-rest-refuses-where-their-fuse-does` names one pair of bars and is P2. By `work/README.md` this reads as P0/P1 ("a normal verb broken on normal geometry"). The row should at least name the plates and be P1.

**3. MINOR, DEMONSTRATED, sure. The door rows do not hold what two of their comments say.**

I ran the ten rows of `parts_whose_rims_meet_rest_quietly.rs` with neither wall read at all (`X_FAULT=skipw,skipv`). All ten pass.

- `parts_whose_rims_share_an_arc_or_cross_rest_quietly` claims to break if the census "reads a wall past it as one that stops at it (a hair into each other is quiet)". It does not.
- `a_post_beside_a_riser_is_quiet_only_clear_of_it` claims to break if a seat "clears two walls on one side of its plane". It does not.
- The PR body is honest about this ("the unit row … and no whole body"). The comments in the file are not. All protection against an unread wall rests on one unit row.

**4. MINOR, DEMONSTRATED, sure. The new "gave up after placing some" finding has no test.**

Where: `census.rs`, `pair_curved_edge_edge`, the branch `answered && Refused`.

- Removing the push (`X_FAULT=quietgiveup`) leaves all ten rows green.
- I tried to reach it with a leaning rod whose third touch is ±2 to ±40 ε off. The sweep does give up at ±12 ε, and it is loud. But it goes through the older route, where nothing had been placed. My trace never fired on the new branch.
- The code looks right by inspection. The body states the behaviour as fact with nothing holding it.

**5. NOTE, by inspection, likely. An `ee_recorded` pair still answers for every meeting of its two edges.**

- A record names cells, not a place.
- With such a record, a second touch of the same two edges is not reported, and a sweep that gave up pushes nothing.
- This is not new. It matters more now that the walls clear beside it. I did not build a scene.

**6. NOTE, DEMONSTRATED, unsure what it means. I could not reproduce the scene of `two-parts-a-clear-gap-apart-are-undecided-once-turned`.**

- I put a round post 0.1 above a plate, its axis on the side x = 3.5. It was QUIET in about 55 variants: several turns, plate depths, post heights and seam angles.
- Two posts 0.1 above two treads of a stair are LOUD, so the class is real.
- The row should give the full plate and the turn.

**7. NOTE, DEMONSTRATED. How the check reads to a newcomer.**

- *Good:*
  - Rounded plates, a post over an edge and a disc on a disc give only the coincidence note.
  - Sunk by 0.001 gives one clear "overlap" finding that names the faces.
  - 0.001 above is quiet.
  - Turned 5° is quiet.
- *Bad (all main's wording, not this PR's):*
  - A gap of 5 ε gives 63 findings.
  - Sunk 3 ε gives "how two edges of the body lie against each other is undecided. Recourse: move the geometry", with no distance and no part named.
  - "There is no way through yet for a designed contact" is shown to someone whose design is fine and whose typing is off by a hair.

## The claims

1. **Reading sound: FELL** (finding 1). The overlap half held on cones, a nearly flat cone, domes, a ball, a leaning cylinder, a loft, grooves and holes.
2. **Sweeps ask for every touch: FELL** for edge × interior. Held for boundary × boundary in what I tried.
3. **A sweep that gives up is loud: held** where I made one give up. The new branch is unreached (finding 4).
4. **Other first-meeting readers: held**, by reading. `shared_edge_run` asks yes or no. The witness search relies on crossings being listed before touches, and says so.
5. **The seat only proposes a plane: held**, by inspection. `declared.area` holds only confirmed pairs with an area contact, and the side is then measured.
6. **One plane for both: held** apart from finding 1. Rows pass at all three ε. Offsets of 0.5, 3, 5 and 30 ε came out right.
7. **One seat among several: held.** Tried two seats, a step, a groove, a tenon, a flush pocket, inside a cavity, a stem through a hole and a mushroom. Every overlap was reported or loud.
8. **Restated rows: held.** `test_validate` was run: 35 of 35, including `test_two_distinct_arms_arrive_off_one_raise`. One weakening: `an_op_that_refuses_two_resting_pieces_builds_with_one_at_a_time` no longer asserts that a seat on record cuts. It does so only `if … is_ok()`, and otherwise accepts `ToolFuseRefused`. Another row still pins the first two pairs.
9. **What gets worse is told: FELL** (finding 2).
10. **Merge with main in `census.rs`: held**, by inspection. A pair found meeting has only the seat attempt left.
11. **Faults:**

| Fault | Ten door rows |
|---|---|
| no seat proposed | 5 red |
| wrong side for the second wall | 5 red |
| first meeting only | 1 red |
| W unread / V unread / both unread | all green |
| each wall against its own plane | all green |
| give-up not pushed | all green |

   The PR says the unit row catches either wall unread and "own plane". I could not run it (below). By reading, it should.

12. **Cost: held.**
    - Scenes without a seat take the same time.
    - 24-scallop plates with a seat, one wholly over the other: 24.6 s against 18.0 s drawn, 40.6 s against 35.9 s turned. This was a debug build on a loaded machine, so the numbers are rough.
    - Crossing scallops take 26.7 s, where main gives up loud in 1.8 s.
    - I did not re-run the 64-post figure.
13. **Filed rows:** the two rims row and the SCALAR row read true. The gap row is not reproduced (finding 6). The cut row is too narrow and ranked too low (finding 2).

## Style (Q1–Q8 of the style lane, all exercised)

- **S1 (Q4, Q5), sure, matters most.** The module head and the README state as proven a sentence that is false for tangent walls. The "What it does not read" list omits them. This is finding 1's class: an argument about points on the plane used for points within the band of it.
- **S2 (Q3), sure, matters.** Two *Breaks if* comments promise what the rows do not do (finding 3). A reader deciding whether `parts` is covered would be misled.
- **S3 (Q1), likely.** `seat_between::beside` is the same walk as the inner loop of `Declared::held_on` in `census.rs`: edges of a wall, `edge_sides`, the other face. `Held::boundary` and `held_on` also build the same struct by two routes in two files. The class is "the face across an edge", written out by hand.
- **S4 (Q7, Q8), likely.** The file is a fair home: small, one question, and it reuses `stands_on` through `stands_over` without copying it. The body says `clear_beside_touch` is a second attempt at the same question. Nothing in the code says so where the two meet.
- **S5 (Q2), likely.** The safety of the `Seat` attempt depends on every sweep having run and pushed. Only prose holds that. `EndBesideRun` is dropped by a non-matching `if let`, and the reason is in another file's enum doc.
- **S6 (Q4), sure, small.** The doc line of `interiors_meeting` in `curved.rs`, and one in `bodies_that_touch_nowhere_hold_no_record.rs`, were edited without re-wrapping.
- **Q6.** Deviations are filed, apart from finding 1.

## Ratings

- **Idiom and structure: 4.** Small, well placed, reuses the existing reading. One repeated walk.
- **Test quality: 3.** Many good scenes at three tolerances. An unread wall is caught by one unit row only, there is no tangent wall, and one new branch is untested.
- **Honesty of docs and comments: 3.** The body is unusually candid about its faults, but the central claim is false, two comments overclaim, and "one cut" is far short.

## Deviations

- **Reported by the PR:** the cause differs from the row's, and it touches SCALAR's and other files.
- **Not reported:** the other refused cuts (finding 2) and the silent touch (finding 1).

## What I ran

- **Builds.** Debug wheel, and the `sweep` and `editor-core` test binaries. Waits for the build slot were about 4 minutes for the wheel, 64 for a release wheel and 31 for the tests.
- **Stopped or lost.** I stopped the release wheel myself, still compiling after 20 minutes. The `topo` lib test build was killed (SIGKILL, probably memory).
- **The PR's ten rows** at all three ε, all passing, plus each planted fault at 1e-9.
- **Python suites:** `test_validate`, `test_checks`, `test_interference`, `test_assembly_eval`, `test_union`, `test_assembly_author`, `test_review_10479` and `test_placements`. All pass.
- **Random pairs** against a computed overlap: about 1,170 in completed runs over the three ε, plus two runs that I stopped early. No silent overlap. The generator has no rounds tangent to the seat, so it could not have found finding 1.

"Main" above means head with the PR's changes switched off by a fault (`noseat`, or `noseat,first,quietgiveup` for the cuts), not a separate build of main.

## Not checked

- The `topo` rows, including the unit row in `seat_between.rs` and `decided_meeting_rows`.
- The restated `sweep` rows. The one test binary I tried held no such rows, and I did not go back for the right one.
- Clippy and the gates.
- The slow sets.
- The PR's own survey.

## Where things are

- Probes are pushed on `review/11556-x` (970cd7d41bc): scenes in `(probe folder)/`. The branch also plants env-gated faults (`X_FAULT`, `X_TRACE`) in `census.rs` and `seat_between.rs`, so it must not be merged.
- My target directory `/home/user/(target)` (13 GB) is still there for a re-read of the fixes. It can be deleted if the disk is needed.
