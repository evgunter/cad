# Review of PR 12209, head 49b1b77b93c

## Verdict: APPROVE-WITH-FIXES

No wrong body that main did not have or that is not of the disclosed kind, and nothing lost that
main shells (claim 4). It serves bodies that main refuses. Three things to fix before the merge:
M1 (`CutOpen` hides the refusal that a person can act on), M2 (up to 47 times slower on a family that
the body does not name) and M3 (the reason given for the near reading is wrong, and no body
of the branch's rows holds it).

**The question of claim 12: keep the near reading and the cause.** The plainer form (the whole
reading's refusal final) loses bodies that main shells. The deciding family is a pin or a groove
along a disc's rim, out of parallel by 1e-5 to 0.1 rad ("pin", below). Of 96 such bodies that
build, 94 shell on main and here, to their volumes, and 53 of those 94 are refused by the
plainer form. But narrow what `CutOpen` says (M1).

"main" is the merge base 90369c243ad, so it holds the other PRs. My mutants are one build of the
head with environment switches (`probes/reach-12209/review/patch.py`). Lengths are in mm.

## Findings

No MAJOR.

**M1. MINOR, fix before the merge. `CutOpen` is what some real shells are refused with, and it
hides the true refusal.** `replace_face::on_the_part_read`. DEMONSTRATED, sure.
- `pin 9:2049`: a disc of radius 10, 5.248 thick, 3 seams from 0.5063; united with a pin of
  radius 1.8070 through it, its axis at x 9.0365, y 3.0602 and leaned 0.001276 rad about y, 3
  seams from 1.7303; `t` 0.514.
- main: `MovedCornersPass { cause: Seam }`, "use a thinner wall, or turn a round wall so that
  its seam stands farther from the other corner".
- Here: `MovedEdgeOffRegion { cause: CutOpen }`, "... in a loop that was not followed whole ...
  There is no way through yet".
- main's words are the true ones: by the closed forms one of the pin's seams crosses the disc's
  wall between the two flat faces before the move, and no longer does after it.
- Five of the 36 such bodies that I ran on both go this way (also 8477, 14249, 20758, 18760);
  the other 31 answer alike. In all five both ends stand on the part that was read and run
  backward: with the forward test off, or `of_loops` false, they give main's sentence again.
- So the cause is too wide. "Both ends are on the part, in the wrong order" is what a passed
  corner looks like. "An end is not on the part", and pieces of one loop (`BranchesPart`), are
  what a cut looks like. I found no body where the first was in truth a cut. If the two cannot
  be told apart, one refusal that says either, with main's way out, still serves better than "no
  way through yet".
- The PR says "I know of no body whose shell ends in `CutOpen`". There are now five.

**M2. MINOR, fix before the merge or put in the body with a row. Round walls a little out of
parallel are up to 47 times slower.** `replace_face::read_across`,
`pair_section::whole_section_ball`. DEMONSTRATED, sure.
- A pair at angle δ has a loop about `2r/sin δ` long. The whole of it is marched, however short
  the edge is and whether or not it then serves. On `pin 1:12` the march ran 332 m for a disc
  5.3 mm thick, and was refused.
- Paired runs, both binaries at once, optimised at level 1, in seconds of `topo::shell`:

| body | lean, rad | main | head |
|---|---|---|---|
| pin 1:10 (disc 6.6 thick, groove of 2.1) | 0.00257 | 0.35 | 16.4 |
| pin 3:26 (disc 9.5 thick, pin of 3.9) | 0.00331 | 0.99 | 37.8 |
| pin 3:25 (disc 3.0 thick, groove of 1.8) | 0.00178 | 0.41 | 14.0 |

- Over 121 pins that shell on both: 148 s to 1195 s (8 times; not paired, so only its size counts).
  None of them gains by it: main shells all 121. In 68 of them the whole reading fails after its
  march, and the near one serves.
- The body names "up to 4.5 times", for fused rods, which is not this branch's (claim 14).
- What tells them: the whole ball beside the near one. In these it is hundreds to many thousands
  of times as wide.

**M3. MINOR. The stated reason for the near reading is wrong, and its use is not pinned by a
body.** The doc of `read_across`, the PR body, and `a_loop_read_near_its_edge_is_known_as_cut`.
DEMONSTRATED, sure.
- The doc says of the fall-back "That is where a rod a few hundred ε thick crosses another at a
  few degrees", for `StepProgress` at the tips. I drew 38 such bosses whose whole reading
  failed: the near reading failed on every one, at all four widths, and no shell came of it. One
  reason: every point of an uncut loop is on some edge, so an edge holds the bad tip.
- Where it does serve is where other walls cut the tips off the body: the pins. There the whole
  reading fails for `CertificateEscalated { limb: Tube }` (44 of 53), `SelfCrossingLocus` (7) or
  a march in the band (2), on thick walls.
- The branch has no body for it. `pin 1:12` is one that is cheap (0.4 s): a disc of radius 10,
  5.312 thick, less a groove of radius 2.2190, axis at x 9.6254, y −3.2646, leaned 4.69e-5 rad;
  `t` 0.489.
- `CutOpen` in `may_turn_on`'s `EndsOf` is not pinned either: `pin 9:10898` shells with it, and
  ends in `CutOpen` without it.

**M4. MINOR. Cone pairs and one-ended bosses are 1.2 to 2.8 times slower, and the body gives
times for rods alone.** DEMONSTRATED, likely. Paired, seconds, main / head: tapered boss 3.8 /
10.6, 3.9 / 7.6 and 5.0 / 9.5; blind hole 3.0 / 6.3; pointed cone 3.5 / 5.1 and 7.2 / 19.1
(refused by both). One was as fast (4.0 / 3.7). I take the cause to be the far loop, which no
edge is on and which is now marched too (not profiled).

**M5. MINOR. The silent crossing is wider than the row says.** DEMONSTRATED, sure.
`work/shell/a-loop-that-no-edge-is-on-crosses-a-cavity-silently.md`.
- "By 2e-6 to 1e-3 of the volume": my blind holes reach 1.6e-2.
- `replace_faces_offset` has it too, on main as here: a pointed boss whose tip is buried comes
  out of the rod's side when its own wall is moved out alone, and the door answers `Ok` (`tip
  3:4 alone`, 1.3e-6 of the volume; `tip 3:25 alone`, a pointed hole, 1.6e-4). The remedy
  belongs in what the doors share, and its "Done when" names only the 11 bodies.

**M6. MINOR. Tracker text left stale.** BY-INSPECTION, sure.
- `region_widths` is gone, and three open rows still cite it:
  `work/honeone/surface-pair-sections-are-classified-by-tables-beside-route.md` (twice),
  `work/shell/a-moved-sections-region-ladder-does-not-climb-on-an-undecided-certificate.md` and
  `work/scalar/which-searches-does-no-question-hold.md`.
- The first says that "a cylinder or a cone against another" is chosen for each edge, which this
  PR changes for bounded pairs.
- The row that the body "closes" has a "What closed it" and is still `status: open`, with "No
  body is known to reach it", which M1 answers.

**N1. NOTE.** `whole_ball` for cones reads `acos` of a dot near 1, off by up to about 2e-8 rad.
A pair that is bounded by less than that could get a ball too small, and its section is then far
off any body. BY-INSPECTION, likely.

**N2. NOTE.** Of 50 predicted-crossing blind holes 18 refuse on both sides with "other shells
make the space it bounds count as material -1 times", which tells a user nothing. It is main's.
DEMONSTRATED, sure.

## The claims

1. **Held.** Derived anew. For a cone, a point `s` along a ruling `d` from the apex stands
   `s·sin∠(d, e)` off the line through the apex along the partner's ruling `e`, and at most `h +
   r` (a cylinder) or the apexes' distance (a cone). The least angle is the gap of two circles
   on a sphere, `max(β−α₁−α₂, |α₁−α₂|−β)`. The other sheet gives no less, since `β ≤ π/2` and `α
   < π/2`. The cylinders' ball is their slabs'. Executed: 20,000 random pairs, leans from 1e-3
   rad, radii 1e-4 to 1e3, equal radii, shared origins, either order. 16,498 met, none outside,
   the worst at 0.800 of the radius, so the inner ball is tight and all the slack is the 1.25.
   No bounded pair (gap over 1e-4) got `None`, and no unbounded one a ball.
2. **Held as far as I drew.** Tapered holes and bosses, tips about the far wall, holes and
   bosses at the rim, equal rods, wide cones with a rod or a hole near the axis, two holes,
   holes wider than what is left of the rod, and one wall moved alone: no wrong body that main
   refuses, but the kind in claim 3. Two arguments. More than two loops cannot be: the section
   is a quartic of genus 1 at most, with two ovals at most. And a loop that stands nearer than
   the edge's own is inside the near ball too, so main could pick it as well.
3. **The cause held; the extent is wider.** I picked blind holes by the closed form alone (floor
   clear of the far wall before, not after, no break of the side): 257 of 4,000 general draws.
   Of the first 50: 30 `Ok` and wrong by more than 1e-7 here, 29 on main; 18 refuse; 2 are `Ok`
   with less error than that. So this PR adds 1 in 50. In 80 blind holes drawn with no such
   choice, 4 are wrong, the same 4 on main. I did not run the author's own 100, so "11, 8 and 5"
   is not confirmed as a count. Other families: M5.
4. **Held.** On both sides: 655 bodies at 1e-9, 38 at 1e-6, 38 at 1.37e-12, and about 160 pins.
   None lost. Gained: 2 of 30 drilled rods, 1 blind hole, 11 of 60 thin bosses and holes; 2 at
   1e-6; 4 at 1.37e-12. From STEP: 105 on the head alone. I ran six of its refusals on main,
   which refuses them too.
5. **Fell.** M1. Its words are true, but they say less than main's.
6. **Held, by argument and by run.** The part is run the way the old edge runs, so a start and
   an end in order on it bound one arc, and the other arc would run backward. A corner that slid
   past an end shows on the next edge, which then runs backward. The 68 pins that shell with a
   cut loop agree with their volumes to 3e-12.
7. **Held for "never lost"; M3 for the reason.** The whole reading's refusal is passed over in
   silence. Where the near one then refuses too, its own words are told; in the 38 bosses that
   was the same kind of refusal. The widths past 1 never served a bounded pair in my runs. I did
   not test them for unbounded ones.
8. **Rods held, and the rest did not.** Drilled rods and like rods at 4° to 14° are as fast as
   main or faster, paired. Something far worse stands between: M2.
9. **Held.** Right for two cylinders of either kind. For a cone the mouth does not vanish: it
   passes to the other nappe. `ApexWindow` is read only where the cone is moved. With the run
   moved alone the refusals were `ApexInsideFace` or `CornerSection`, as the doc of
   `section_components` says, so "its face's window then refuses first" is not true of every
   door.
10. Mutants, run:

| mutant | red | green |
|---|---|---|
| no whole ball | the ball row, `a_loop_longer_than…`, `an_edge_round…`, `a_hole_at_a_degree…`, `a_hole_that_breaks_out…` | `a_mouth_that_goes_alone…`, `a_floor_through…` |
| ball × 0.4 | those four and `a_floor_through…` | `a_mouth_that_goes_alone…` |
| ball × 0.5 | the ball row (rows of `shell_pipe_tee` not run) | |
| ball × 0.64 (0.8 of a tight one) | `a_loop_longer_than…`, `a_hole_at_a_degree…`, `a_hole_that_breaks_out…` | `an_edge_round…` and the two others |
| ball × 10 | the ball row | all six of `shell_pipe_tee` |
| `CutOpen` out of `EndsOf` | none of the tests names it; `pin 9:10898` goes red | |

   `of_loops` false, and the forward test off: `a_loop_read_near_its_edge…` should go red for
   each, by its assertions. **Not run**: `topo`'s test build was killed for want of memory.
   `stands` in `cuts::move_past_cuts` has no row that I can find.
11. **Partly fell.** README, audit row and the closed row say what the code does, but for M3 and
    M6.
12. **Fell, in favour of the code.** Bodies reach it, it serves them, and the plainer form loses
    53 of 94.
13. `a_hole_at_a_degree_shells` goes red with no ball, at 0.4 and at 0.64. The unit row was not
    run (10).
14. **Told: it is not this branch's.** Rods of 10 with 5 or 9 at 1°, 3° and 5°, 2 to 3 arcs, `t`
    0.5, paired, seconds, main / head: r 5: 14.0 / 13.0, 9.4 / 9.3, 7.1 / 6.4; r 9: 21.5 / 15.2,
    8.9 / 8.6, 11.9 / 11.6. All shell on both. These are my own bodies, not the table's, which I
    did not have.
15. `read_across` is the one place that chooses among balls, but the ball that it is handed is
    made in two others, `moved_region` and `wider_than`, the second called from
    `past_its_reading` and `over_a_wider_ball`. That is fair. The two causes are both needed:
    one is an edge outside its ball, the other an edge that its curve does not run.

## Deviations

- Reported: the silent floor, `CutOpen` with no body, the 1° row that stands down at 1e-6, rows
  not run against a mutant, poses not run on the head.
- Silent: `a_hole_at_a_degree_shells` stands down with a bare `return` where
  `test_utils::vacuity::stood_down` is asked for (implementer-discipline §8). The near reading's
  real use (M3). The cost on cones (M4) and pins (M2).

## Rubric

- **Idiom and structure: 4.** One closed form replaces the shared ball and a fall-back;
  `cut_open` is one more flag on `EdgePlan`, which every site that builds one now sets.
- **Test quality: 3.** The ball row is tight both ways, and the rows of `shell_pipe_tee` go red.
  The new cause is held by a pair that no shell reaches, where bodies exist.
- **Doc and comment honesty: 4.** Costs and gaps are told freely, and the unknown is called
  unknown. The reason for the near reading is asserted for the wrong family.

## Style

Exercised: Q1 to Q7. The first three matter most.

- **Q5, sure.** `read_across`'s third bullet explains the code by one pose that it does not
  serve (M3), and it is the longest text there. Its last sentence runs on from bounded pairs to
  unbounded ones with no break.
- **Q3, sure.** `a_hole_at_a_degree_shells`: the bare `return` at a coarse ε.
- **Q7, likely.** `cut_open` is known on `OverBall`, copied to `EdgePlan`, and there turns off
  `on_its_turn` in a closure of `move_charts`. An edge "read whole" or "read in part" would do
  as one value on the plan, beside `runs_past`, which says a neighbouring thing.
- **Q1, likely.** "Over the ball, once wider" is spelled three ways: the ladder of widths,
  `past_its_reading` and `over_a_wider_ball`. The PR names the first as the one place.
- **Q2, sure.** `PairSection`'s "over a ball that holds the whole of it" is an invariant that
  the caller keeps, by `pair.filter(|_| whole)` in `derive_edge`; the slot takes whatever region
  comes first.
- **Q5, sure.** The doc of `past_its_reading` has a sentence with two colons and "as they
  landed" adrift from "corners". I could not read it at first.
- **Q4, sure.** The stale rows of M6. `rg region_widths work` finds them all.
- **Q6, sure.** The times in the body have no register, and M2 shows why one would help: a body
  of small lean belongs among the timed ones.

## What I ran, and what I did not

- Ran: the probe crate `probes/reach-12209` on the head, the merge base (the first pair of
  binaries told apart by checksum; the refusal's text is in the head's and in neither of main's)
  and the mutant build. Each `Ok` is held to the boolean of the inset primitives and to a
  quadrature of my own that reads nothing off the kernel, and to tier 3. The ball probe;
  `geom-brep`'s ball rows; six rows of `shell_pipe_tee` under four mutants.
- My own reference was wrong twice: it moved the buried end cap of a boss, and took the sign of
  a lone offset of a hole's wall the wrong way. I checked the three `equal` ones by a second
  quadrature and re-ran the lone offsets. Two `nested` bodies and one tapered boss, alike on
  both sides, I put down to the buried cap and did not check.
- Not run: `topo`'s unit rows (memory), the other rows of `shell_pipe_tee`, the author's 100
  blind holes and its table's rods, main's side for most of the STEP bodies, and pins at another
  ε.
- The machine was shared, so I trust only paired times.
- My `topo` test build ran the machine out of memory. It may have hit another lane.
- Isolation: I read none of the closed places. To find my own transcript I searched the newest
  files of this session's subagent directory for a line of my own output, by file name only.
- Start 17:35 UTC, end 21:33 UTC, 2026-12-29. About half of it was waiting for the build slot.
- Tokens, to just before this was written: input (uncached) 134, output 84,513, cache write 4,733,150,
  cache read 12,111,013.
