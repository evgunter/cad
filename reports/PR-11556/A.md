# Review (this reviewer) of PR 11556, head 45a372aef0

**Verdict: APPROVE-WITH-FIXES.** I found no silent wrong answer: no overlap went quiet, and no touch went unsaid. Finding 1 should be settled before merge. The cut that gets worse is a whole class, and it includes the PR's own headline scene. The filed row gives an incomplete cause, and the refusal gives wrong advice.

**Probes:** branch `review/11556-x` at `2c5060a8a0d`, folder `(probe folder)/`. Planted faults sit behind the env var `X_FAULT`, so one build runs them all. "Main" below is a real build of the merge base's `crates/topo/src` (15acb48aec5) through Python. "Main-like" is this head with no seat proposed. The two gave the same answer on all 152 Booleans of the table.

## Findings

**1. MAJOR, DEMONSTRATED, sure. "One cut that main builds is refused" is a class of ordinary shapes, and the refusal misdirects.**
(PR body, *What gets worse*; `work/heldrecords/a-cut-by-two-parts-at-rest-refuses-where-their-fuse-does.md`; the refusal is `ToolFuseRefused` from `boolean/nary.rs`.)

I cut a block by an assembly of two parts at rest, over 19 pairs of outlines and 4 poses. Of the 76 cuts:
- **16 build on main and refuse here**: 8 pairs, in the two poses where the seat is outside the target.
- 4 build here and refuse on main ("smaller radius" and "disc tangent inside", seat in the target).
- No volume differs where both build, and no union changed.

The 8 pairs are:
- two like plates with all corners rounded
- a rounded plate on a square one
- two like plates with one corner rounded
- a one-corner plate on a square one
- a keyhole (a disc on a slot of its own radius)
- a slot flush in a bar
- a slot on a longer slot
- a rounded block flush with one side

So the scene that this PR makes quiet is one that it makes uncuttable as a single tool. The row and the body name only `SEATS[2]`.

- **"Their fuse refuses, so the cut does" is incomplete.** Through the document, `Node.union` of the same two parts builds. A cut by that union also builds, with the right volume, for all 8 pairs and for the row's own `SEATS[2]`, seat in or out. So the parts do fuse, and what refuses is the tool's own fuse. I did not trace why.
- **The advice is wrong.** The user reads "an edge of the first operand touches or crosses a face … Recourse: move the geometry". Uniting the parts first works, and so does cutting with one at a time. With the seat inside the target, main refused with the working advice.
- **P2 is too low.** "A normal verb broken on normal geometry" is P0's wording in `work/README.md`. `[topo.cut-material]` also promises that nothing of the tool's inner meetings reaches the result. I would say at least P1.
- **Least to settle before merge**: the refusal names a recourse that works, the row lists the class and the union that builds, and the band goes up. Better is to fall back to reading the tool's solids as main did where the fuse refuses.
- **What softens it**: it is loud, and `subtract(target, [a, b])` still builds.

**2. MINOR, DEMONSTRATED, sure. A second change to cuts is not told.** Post over an edge, disc across disc, and block half over a hole, with the seat in the target, now end in "name emission failed: no naming rule covers this construction". Main refused them as touching themselves. Both refuse, and the new advice (unite first) works; I ran it for the post and the discs. The body says that cuts by the second pair of bars "build now". That was shown at the kernel door, and through the document its look-alikes do not build.

**3. MINOR, DEMONSTRATED, sure. No row holds "a sweep that gives up pushes its own finding"** (`census.rs:9015`). I made every meeting of two edges that places a point also give up:
- With the push, the body is loud, so the claim holds (5 of the 11 rows I ran go red).
- With the push removed, all 11 pass and the scenes are quiet. This line now stands alone between a give-up and silence, since the walls no longer back it up.

**4. MINOR, by inspection, sure. A restated row lost strength** (`an_op_never_joins_two_pieces_that_rest_on_each_other.rs:834`). It used to assert that a cut with both parts on record is `built(...)`. Now `is_ok()` goes to `continue`, and a refusal falls through to a branch whose accepted kinds gained `ToolFuseRefused`. If the first two seats stopped cutting, this row would stay green. `a_cut_by_two_bars_at_rest_…` still guards those two. Name the one pair that refuses.

**5. NOTE, DEMONSTRATED, sure. Leaving both walls unread turns no whole-body row red**: 11 rows in editor-core and 36 in sweep. My fuzz did not make it matter either: 6 scenes turned quiet, all sound. The PR says so honestly. The unit row is the only guard of the reading.

**6. NOTE, DEMONSTRATED, sure. The filter "confirmed over an area" can be dropped with no row red** (`seat_between.rs:76`, the 11 editor-core rows). I think it is a narrowing and not part of the soundness, since the plane is measured anyway. The head does not say which it is.

**7. NOTE, by inspection, likely. With an edge–edge record on the pair, a give-up is not pushed** (`answered` is false when `recorded`). Main was the same, but its undecided walls kept the body loud. I know of no operation that builds such a body.

**8. NOTE, sure. The hosted gate has not tested this head.** `gate ok` is green, but the PR is a draft: lint, tests, slow set and Python were all skipped. The evidence is the author's local runs, plus what is below.

## Claims

1. **Soundness: held.** Attacked with cones, spheres, tori, cylinders, lofted (spline) walls, leaning rods, splines on splines, and lips that come back to, short of or past the plane. Near-level walls stay loud: rims up to 4,000 ε apart whose walls are 0.1 to 4 ε apart are found or undecided.
   - Fuzz with a computed overlap: about 1,340 scenes, of which about 74 are quiet because of this PR. About 360 were aimed at rims that cross, over the three tolerances.
   - **No overlap was quiet.** Four "overlap" answers looked wrong. I replayed three: two were my oracle's resolution, and one was a pose inside the band where the main-like run says the same. The fourth was 0.2 ε deep, also in the band.
2. **Every touch is asked for: held**, for a lip ring on a rim, on a face, at one point, and across rims, each at 0 and ±½ ε. A rim against the *inside* of a round wall is asked too, which the head's list leaves out.
3. **A give-up stays loud: held** when forced, but no row guards it (finding 3). I met no natural give-up.
4. **Other first-meeting readers: held by reading.** `shared_edge_run`, `meeting_witness`, `share_a_run` and `loop_crossing` ask whether two edges meet, or use a crossing, which is listed first.
5. **A false record cannot clear: held by reading.** `area` is filled only after `confirms` and `pair_contact`. The restated shelf row covers a sunk shelf with the record. I ran no stale record of my own.
6. **One plane for both: held.** Tiny seats (1e-3 and 1e-2), leaned 0.2 to 30 ε, with walls meeting 4 away: 288 poses, none falsely quiet, the same at all three tolerances.
7. **Several seats, pockets, cavities: held.** 90 poses (tops flush, sealed cavity, in the material on the cavity's own planes, through both faces), as drawn and turned. Every overlap was reported. The stepped fuzz agreed.
8. **Restated rows: right to change, except finding 4.** `test_validate.py`: 35 of 35.
9. **What gets worse is all told: fell** (findings 1 and 2).
10. **The conflict's resolution: held by reading.** A pair found meeting gets the seat attempt alone. Axis gaps, the pair's own reading and the touch are filtered out.
11. **Planted faults:**

| Fault | Red rows (11 in editor-core) |
|---|---|
| no seat proposed | 5 (and 4 of 36 in sweep) |
| the second wall read from the wrong side | 5 |
| the first meeting only | 1, as the PR says |
| either wall or both unread | 0 |
| any pair of faces proposes a plane | 0 |
| a silent give-up | 0 |

    I could not run the unit row: `topo`'s test build was killed twice for memory.
12. **Cost: held.** 25 posts and holes, processor seconds, head against main:

| Scene | Head | Main |
|---|---|---|
| over the rims | 8.9 to 9.1 | 5.0 to 5.1 (150 findings) |
| seated clear of the holes | 8.3 | 8.5 to 9.4 |
| hovering | 1.3 | 1.3 |
| pegs in holes | 2.3 to 2.8 | 2.9 |

13. **Filed rows:** the two ATREST rows and SCALAR's read true, and P2 fits them. I did not rerun their scenes. The HELDRECORDS row is incomplete and banded too low (finding 1).

## Using it as a newcomer (Python)

- 19 pairs, as drawn, skewed and spun by 0.3, at all three tolerances: all quiet. The same pairs 1 mm or 30 ε in were all "overlap", and 1 mm or 30 ε above were all clear.
- "Place A and Place B overlap, bounded by … move the two apart, or combine them" is clear.
- A quiet seat still prints one advisory per coincidence ("rests against … mate it"), nine for two rounded plates. They are clear and long.
- **Being 5 ε off is not clear**: 63 findings for two rounded plates, none saying "these are 5e-9 apart". A bump that touches beside the seat says "no way through yet". I did not compare either with main.
- Two rounded plates take about 67 s in a debug build with all checks on. That is the advisory check and not this PR (82 s main-like).

## Style (exercised Q1 to Q8)

- **Home and shape: right** (sure). `seat_between.rs` is small, and reusing `stands_over` with a plane handed in is the right split, not a near-copy.
- **Matters most, Q4, sure: two comments went stale.** `census.rs:8791` and `curved.rs:22` still say that pass 5′ reads through `interiors_meeting`, the first meeting. It now uses `interior_meetings`. The first also still speaks of "the meeting point".
- **Q2, likely.** The argument that the sweeps ask for every touch is told in about seven places: this head, the README, the module docs, two arm 2 comments and two in the backstop. Nothing ties it to the sweeps, so a sweep that changes will leave some of them wrong.
- **Q1, likely.** `beside` walks a wall's edges to the faces across them, as `Declared::held_on` does inline. `Held::boundary` then finds the shared edges again by intersection. That is one relation spelt three ways.
- **Q7, unsure.** In the backstop, `!meets` is applied three times along one chain, and `seats` is a `OnceCell` shadowed by a closure of the same name. Two lists of attempts would read more easily.
- **Q7, unsure.** `EndBesideRun` is ignored by the one reader that tells the two reasons apart. That the vertex passes cover it is only a comment.
- **Q3, sure.** `a_touch_beside_the_seat_is_said` counts rows plus findings `>= 2`, so an extra unrelated row could stand in for the touch.
- **Q6.** The worse cut is scheduled, at too low a band. Finding 2 is not scheduled.

**Ratings**
- Idiom and structure: **4**. One small module on an existing reading; the backstop's chain is getting dense.
- Test quality: **3**. Good scenes through the real door, but the reading rests on one unit row and the give-up on none.
- Honesty of docs and comments: **4**. Limits and faults are told plainly; *What gets worse* understates its class and its cause.

## Deviations

- **Reported:** the cause differs from the row's; edits in SCALAR's `stands_on.rs`; the worse cut; Python and most slow sets not run.
- **Not reported:** the breadth of the worse cut, the naming refusals, and the weakened assertion of finding 4.

## Run and not run

- **Slot waits:** about 8, 5, 35 and 43 minutes. The review ran past two hours.
- **Processes:** I stopped only my own. The worktree is clean.
- **Not checked:** `topo`'s own tests, including the unit row and `decided_meeting_rows`; the full fast sets; clippy; the viewer, demos and STEP; the author's 64-post scene; whether the slow row `flag_and_pivot_structural` is red on main.
- **On the brief:** claim 9's "one cut" is the PR's own framing, and it does not hold.
