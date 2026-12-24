# Review `q` — PR 10435 at `518a6847c02`: a planar loop's turn

**Verdict: APPROVE-WITH-FIXES.** No loop was read the wrong way by anything I ran or derived. The proofs of a point and of the area hold. What is wrong is on the refusing side: one refusal that the base does not make, legal loops refused far past what the PR body states, and a reading that moves with the starting edge.

Rows: branch `scalar/review-loop-turn-q` (head `0102bef263`, three commits on the frozen head, no trailers). `crates/topo/src/loop_winding/review_q_rows.rs`, one row in `merge_faces.rs`' `winding_arm_tests`, `crates/sweep/tests/review_q_refusal.rs`. Three of them are red on the head on purpose (findings 1 to 3).

## Findings

**1. MAJOR — DEMONSTRATED — likely. The merge refuses a face that the base merges: a sliver ring beside the one certain outline.** `merge_faces.rs` `merged_outline_ring` (head line 3553) returns `Escalated(LoopTurn)` on the first unread loop, before it looks for the unique positive one. The base reads such a loop `Zero`, counts it as not positive and returns the outline (`(&[(slot, _)], _, _) => return Ok(slot)`). Row `review_q_a_sliver_ring_beside_the_one_outline_leaves_the_outline`: a unit triangle and, as its ring, a triangle 0.3ε high. Base at `bdec82403b9`: passes, `Ok(None)`. Head: `Err(Escalated { decision: LoopTurn([..]) })`. The doc's reason, "since it may be the outline", does not hold where another loop is positive for certain: a second positive loop is `SeveralPositive` either way. Demonstrated at the door with a planted ring. I did not show a merge that leaves such a ring, so its reach from a document is open, and that is what decides whether it stays a MAJOR.

**2. MINOR — DEMONSTRATED — sure. Loops with a point far past ε from every edge are refused, and the PR body's bound on them is false.** The body says the deepest refused point stood 1.10ε off and the widest such loop is about 2.2ε. Row `review_q_corridors_meeting_in_a_pocket_are_refused_whatever_the_pocket_holds`, at ε 1e-6, 1e-9 and 1e-12 alike:

| loop | a point this far from every edge | answer |
|---|---|---|
| 4 corridors 1.9ε wide meeting in a pocket | 1.34ε | refused |
| 6 corridors | 1.90ε | refused |
| 12 corridors | 3.67ε | refused |
| 40 corridors | 12.1ε | refused |
| star of 5 narrow points, 1 m long | 1.90ε | refused |
| star of 40 narrow points | 12.0ε | refused |

The pocket can be any size: it lies at the corners of long edges, so no middle and no eighth of an edge is near it, and `deepest`'s climb (`turn.rs:571-590`) makes at most 24 moves of about ε and does not leave a corridor's flat ridge. The base does not read these either (mean width 0.9 to 1.9ε: in band or Zero), so nothing regresses. DESIGN's bullet carries no *Not yet* for it: its *Not yet* lists only units 3 and 4, and the tracker row repeats the 1.10ε figure. From a sketch these shapes do not reach the reader at ε 1e-9: `profile` refuses them first (finding 9).

**3. MINOR — DEMONSTRATED — sure. One loop is read or refused by which edge it starts from.** Past 256 edges `looked()` (`turn.rs:507`) steps from edge 0. Row `review_q_a_reading_does_not_move_with_the_edge_a_loop_starts_from`: a strip 1.5ε wide of 1,005 edges with one pocket 20ε across (a point 10ε off). Started from eight successive edges: read, read, read, refused, read, read, read, refused. Never the opposite turn.

**4. MINOR — BY-INSPECTION, cost DEMONSTRATED — sure. A point beside an edge never reads a loop that the area does not.** `turn_about` (`turn.rs:645`) believes a point only if `area_past(&[turn])` holds, which is `turn_of_area`'s own threshold. So the 32 attempts before `Attempt::Area` only fill `said` and `rooms`, and a loop with `A ≤ ε·P` is read at `Attempt::Points`, after every look and every disc. Two things follow:
- The body's "the first point beside an edge read 50,836 of the 50,852 loops" is the order of asking, and its "that attempt is there for its proof, which rests on no premise" is not what the code does. The mutant that the body reports green (no point asked beside the edges) is green by construction.
- A legal loop read off a point costs the whole search. `review_q_cost_of_a_loop_read_off_a_point_alone`, dev build: a 40ε square with a 0.3ε tail reads in 0.32 s at 406 edges and 2.85 s at 4,006; a rectangle of the same extent in under 1 ms.

**5. MINOR — DEMONSTRATED — sure. The `π·ε²` charged for each dropped edge is unpinned.** Mutant: `moved_area` (`turn.rs:1018`) without the `dropped` term. 125 rows of `loop_winding`, `merge_faces`' winding arm, `boolean::join` and `fate`: all green.

**6. MINOR — BY-INSPECTION — sure. Check 6 now calls a loop a defect that the base passes**, against the implementer brief ("it may not start to call a loop a defect that it passes today") and against claim 12. The body says so under "What moved" and not under "Where it departs". A loop of mean width 2ε to 10ε, inverted, was in band and exempt, and is now `LoopRoleInverted`. I think the new answer is the right one, since the turn is proved. It needs your ruling, not mine.

**7. NOTE — BY-INSPECTION — likely. "That is the rule and no concession" rests on bending the edges.** The medial-axis movement sends each point of an edge to a different place, so a straight edge does not stay straight. Moving only its three corners by less than ε cannot turn over the equilateral triangle of side 3.4ε (half its least altitude is 1.47ε). If "its points" in DESIGN means the corners, the reader refuses triangles of side 2.31ε to 3.46ε beyond the rule.

**8. NOTE — BY-INSPECTION — unsure. Two closures the proof assumes.** `sides_of` (`loop_winding.rs:438`) now skips a null edge where the base read it as its chord, so the chain closes only if the two copies are one point exactly. `beside` (`turn.rs:702`) takes a curved edge's ends from `carrier.eval`, and a chord's from the vertices, so the angle sum is a whole number of turns only if they agree.

**9. NOTE — DEMONSTRATED. No refusal raised from a document.** `review_q_refusal.rs` extrudes my shapes and runs the four Booleans. A strip 1.5ε, the 1.9ε corridors and the star are refused by `profile` ("whether a segment has any length is undecided", "which side of a chord a point lies on"). A strip 12ε and 40 corridors 12ε wide build through all four Booleans. So I read the sentence only as composed (Style 3).

## Claims

1. **A point is proof: held.** Straight-line homotopy never reaches `q`. Dropped edges cancel in the winding wherever they move. Curved pieces: the ellipse bound and the chord's angle are right. Mutant "winds past zero, not half a turn" reddens two rows.
2. **The area is proof: held**, and by more than the module says: it needs only that no point is wound twice. With both signs, `A₊ − A₋ > ε·P` still gives a positive piece a deep point. `dropped` bounds the cycles past the first, one too many. Two distinct edges along one segment are both charged. The term itself is unpinned (5). The converse: see 7.
3. **The premise, caller by caller: not settled.** Read, not executed. I found no caller that hands over a doubled loop.
4. **Believed only where nothing denies it: held, with 3 and 4.** A simple loop cannot fail it in exact arithmetic. Two readings part as read against refused (3), never as opposite turns. The area answers over a contrary noted point only on a loop with both signs, which the premise rules out.
5. **Curved stand-off: held by inspection**, not probed per carrier kind.
6. **What is refused: falsified as the body states it** (2). "Built by main": none found in the reader itself, since the base reads at `2A/P > 10ε` and the head's area reads from `2ε`. The one case is the merge's handling (1).
7. **How a point was found is no part of the proof: held.** Every `choose` is followed by a certified `Clearance`, `Winding` or `Area`. The search does change read against refused (3).
8. **The record: held by the PR's row**, run at three ε; the five records not inspected one by one.
9. **Boxes: held by the PR's rows**; no row of my own at `Interval`.
10. **Same way as main: not counted.** By the thresholds, "only by main" is empty apart from 1.
11. **The refusal: not settled end to end** (9).
12. **Check 6: falsified** (6).
13. **Ring lane: rows pass at three ε.** Seeds 5333 and 5564 not run.
14. **Cost: partly.** Unread zigzag, dev: 0.43 s at 400 edges, 4.41 s at 4,000 (the body: 0.44 and 4.6). Plus 4. No Boolean timing, no spline edges, no release build.
15. **DESIGN and the ledger: held but for the missing *Not yet*** (2). No planar door divides an area by a perimeter.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The two that matter most are 1 and 3.

1. **Q5/Q2, sure.** `turn.rs:131-134` (`LOOKED_FIRST`) says the area "reads almost every loop that the first of them do not". It reads every loop they read (finding 4). The module header's step 1 promises a reader that the code makes a note-taker.
2. **Q4, sure.** Stale prose: `chord_join.rs:4070` "the planar arm's mean width `2A/P` (F4)", and `validate.rs:1686` "the planar winding's (`LoopWindingRead::RingRun`)". Class: prose naming the old predicate; `docs/K-REPORT.md` still tabulates `bool_ring_run_winding`.
3. **Q1, likely.** The refusal's subject is spelled four times: `TURN_SUBJECT`, `finish.rs:1849`, `section.rs:225`, and the test copy at `refusal_routes.rs:2552`. Its ending comes three ways: `TURN_GAP.recourse` in the merge, `Ending::Lever(TURN_GAP.lever)` in the Boolean, the split's and section's own levers. "Move those two edges clearly apart" points at edges the sentence never names: they are keys of the working body, or `Closing`.
4. **Q7, likely.** `gap_reading` (`turn.rs:874-882`) reports a gap decided positive as rejected by a gate that "passes on Zero". On a loop the search missed, the two edges are clearly apart and the diagnostic says the opposite of the recourse.
5. **Q7, likely.** The attempts are not independent: `said` and the `RefCell` of `rooms` carry state from one to the next, and `deepest` reads what earlier attempts left. `read_in_turn` reads as a list of tries of one question; this is one search cut into its steps.
6. **Q3, likely.** `a_loop_whose_edges_are_definitely_apart_is_read` cannot find finding 2's class: a loop whose edges are all definitely apart is read by its area. The promise that needs a row is "a loop with a deep point is read".
7. **Q6, sure.** Disclosed and unscheduled: the premise failing in two of PR 10104's rows; the random row being evidence only; the 46 of 5,291 (now known to be unbounded) with no tracker row and no *Not yet*.
8. **Q6, likely.** The body's cost and count tables come from an instrument that is not in the diff, taken before the search was added. Nothing reddens if they stop being true.
9. **Q7, unsure.** `BooleanDecision::LoopTurn([LoopTurnEdge; 2])` puts `EdgeKey`s of an intermediate body in a public decision. I could not tell whether a caller can resolve them.
10. **Q2, unsure.** `turn.rs`' 73-line header argues the converse at length, and it is the part that decides nothing in the code.

## Executed

- Built head and base (`topo` test profile), each in its own target directory.
- My rows: 7 in `topo` (3 red by design), 1 in `sweep` (117 s). The merge row on base (green) and head (red).
- The PR's rows of `loop_winding`, `winding_arm_tests`, `folded_run`, `ring_run`, `fate::tests`, `zero_winding_row`, `check_6`: 71 of 71 at ε 1e-6, 1e-9 and 1e-12.
- Mutants: no `π·ε²` for a dropped edge (green, 125 rows); winding past zero (red: `the_shapes_no_movement_reverses_are_read`, `the_record_holds_the_turn_once`).

**Not executed:** the whole `topo`, `profile`, `sweep` and `editor-core` suites (my one attempt was killed for memory while linking, and I did not start it again); the instrumented count of claim 10; Boolean timings base against head; spline-edge timings; a release build; seeds 5333 and 5564; `revalue` and parity rows.

## Deviations

- **A step off an edge in place of a ray** (disclosed): better than the brief, since a ray says nothing about a movement.
- **Check 6 reads thin loops both ways** (disclosed under another heading): finding 6, owes a ruling.
- **The merge refuses on any unread loop** (silent): finding 1.
- **A point is believed only with the area or at the end** (disclosed as a safety, its cost and its effect on step 1 not): finding 4, owes either a row file or a change.
- **Refusals beyond the rule** (disclosed with a bound that is false): finding 2, owes a *Not yet* and a tracker row.
