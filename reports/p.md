# Review `p`: PR 9799 at a52814f0f6a

**Verdict: APPROVE-WITH-FIXES** (M1 to M3 before merge). The order of the reading is the ruling's, and the 0.5ε / 5ε / 15ε behaviour holds.

"Own-point control" below is a switch I added that returns the crossing's own point right after step 1. It stands in for main's reading; I did not build main.
Rows: branch `scalar/review-trim-side-p`, commit e0ce5f479 (two rows red at the head, one green).

## Findings

**M1. MAJOR, DEMONSTRATED (red row), sure. The fallback for an unread member picks one of two edges.**
- Where: `face_reading.rs::trim_side`, the `for edge in &boundary.edges` loop. It returns the first point that reads on a member and never makes the "two places" check.
- Case: a straight cubic, 0.5 zero bands over one edge and 0.5 under the opposite one, the edges 1000 zero bands apart. `f64` refuses `TWO_MEETINGS_OF_THE_TRIM`; `Interval` answers `edge`. Same at ε 1e-6, 1e-9, 1e-12.
- The PR's `a_crossing_near_two_edges_of_the_trim_refuses` runs at `f64` only, so it misses this.
- Red row: `an_interval_crossing_near_two_edges_of_the_trim_refuses`.

**M2. MAJOR, DEMONSTRATED (red row), sure. Step 2 gives a crossing to a trim edge its curve reaches only after leaving the surface's band.**
- Where: `stretch.rs::near_surface` runs to twice the escalation. That is safe for skipping a member, but step 2 uses the same run to assert "one meeting", where including too much changes the answer.
- Case: a unit circle rises through a plane face, crests 12, 15 or 19 zero bands above it (K = 10, so decided off), and comes down through the trim edge. The first crossing is deep inside the face, yet reads `OnEdge` at the second crossing, 310 to 390 µm away at ε 1e-9. At 21, 25 and 40 it reads `In`. Same at all three ε; the own-point control is green.
- Consequence: I found no wrong body. The curved lane splits and re-queues both pieces, and `an_arc_through_a_face_and_out_over_its_trim_edge_is_split_at_both_crossings` is green. What is wrong is `trim_side`'s answer and its "one meeting" claim. If you weigh only final bodies, this is a MINOR.
- Red row: `a_crossing_is_told_apart_from_the_curves_next_crossing_on_the_trim`. Stopping the run at one escalation turns it green and leaves the bearing rows green; I did not check that this is otherwise safe.

**M3. MAJOR (red gate), DEMONSTRATED, sure. The deleted `Reach::bands` is still linked.**
- `geom-core/src/solved.rs:19` has the intra-doc link `Reach::bands`. `cargo doc -p geom-core --all-features --no-deps` with the doc gate's lint flags fails on it, and it is the only error.
- `geom-brep/src/curve_face/cross.rs:262` cites it too, in a plain comment.

**m4. MINOR, DEMONSTRATED, sure. The new refusals reach the user in false words.**
- An `Unsupported` or `Exhausted` from `trim_side` goes through `reduce.rs::plane_refused` to `CurvedPierceUnsupported`: "touches or crosses a curved face of the other operand away from that face's edges". For a straight edge at the rim of a flat face, both parts are false.
- Reproduce: put the 0.5 m half-width back in `a_far_line_crossing_a_plane_at_a_small_tilt...` at ε 1e-6; it refuses `CurvedPierceUnsupported`.
- `TWO_MEETINGS_OF_THE_TRIM`, `RUN_ALONG_THE_TRIM` and `MEETING_OFF_THE_TRIM` are dropped on that path.

**m5. MINOR, DEMONSTRATED, sure. Two moved answers are missing from the body.**
- `a_far_line_crossing_a_plane_at_a_small_tilt...`: on its original face (±0.5 m) at ε 1e-6, the head refuses and the own-point control splits. The PR widened the face to ±40 m. The refusal looks like the ruling's; the body must name it.
- `a_root_beside_an_arc_end_in_the_bands_own_parting_escalates` was renamed and its pose went from a refusal to `OnVertex`. This is the refusal-to-answer kind you asked for (not `In`/`Out`).

**m6. MINOR, DEMONSTRATED (green mutants), sure. "Near the surface" is unpinned.** With `near` returning the whole span, all the PR's rows and the `reduce` + `face_reading` + `curved` rows (177) stay green. M2's row reds it. The other green mutants are listed under claim 11.

**m7. MINOR, BY-INSPECTION, likely. A search's iterate is now stored.**
- `Span::beside` returns `polish::pair_held`'s iterate, and `trim_side` hands it on as the split parameter. `work/scalar/places-held-at-t-re-enter-through-from-computed.md` lists `pair_held` on the premise "none stores it", which is no longer true.
- At `Dual<Interval>` that iterate carries a zero tangent. The geom-brep README says a proposal becomes a stored `T` "through one door".
- `spline_face`'s `Meets` arm already stored a pass parameter, so part of this is older. No dual was run.

**m8. MINOR, BY-INSPECTION, likely. A kernel fault can be set aside.** `trim_side` returns on a meeting before it reads `located.fault()`, so a fault on one member is lost where another member met. The module doc says a fault is never set aside.

**n9. NOTE, DEMONSTRATED, unsure it is wrong.** One edge at 0.5 and the opposite at 1.5, 5 or 9 zero bands reads `edge`, though the second is undecided. At 0.5 the pair refuses. The ruling may intend this; the code should say so.

**n10. NOTE, sure. One of the three CI reds is not fixed, and is not this PR's.** `every_withdrawn_tolerance_stays_withdrawn` fails at the head at all three ε (`transverse_frame_reach_past_tangency ... Pass`). It is an open main red: `work/green/main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency.md`.

## Claims

1. **Order: held; the length clause falsified.** No sine is used, but the run's over-inclusion decides an answer (M2).
2. **Run holds what it must: held by inspection** for dips, `over` and the cone. It also holds too much (M2). A spindle or spline surface gives the whole span; `route` has no built arm for a spindle and spline faces take `spline_face`, so I found no live path. Dual not run.
3. **Prefilter: held by inspection** (middle, half length at greatest speed, plus the escalation). Centring on the run's end goes red; dropping the escalation stays green. Rational spline not run.
4. **Ends: held by inspection.** An interior run end is decided past 2Kε from the surface, a trim meeting is within about ε of it, so they are more than Kε apart. Counting `Hit::End` as a meeting stays green, so it is unpinned.
5. **Split point: partly falsified.** Two crossings can both be answered at one meeting (M2); the re-queue separates them. No reader of the lost reach found, but see m7. The other operand's reading of the same pair: not settled.
6. **Two meetings: falsified** for the fallback (M1). In the pass's own branch, removing the check goes red.
7. **`beside` only finds a place: held as to the decision**, since the trim's reading confirms the point. Its parameter is stored, though (m7), and it does not say which edge (M1).
8. **`spline_interior`: held by inspection**; its one caller is the `Boundary::Clear` arm. A wide `Interval` box escalates typed. Not executed.
9. **Deleted rows: held.** The reach guarantees went with their readers. Still wanted: "one answer for every candidate", now resting on the run, which m6 shows is unpinned.
10. **Moves listed: falsified** (m5). None went to `In` or `Out` in what I ran.
11. **Rows can go red: held for the two named**: step 2 skipped is covered by the author's stated mutant, which I did not rerun alone; step 3 at the point alone reds three rows. Green and should not be: whole-span run; escalation dropped from the prefilter; `Hit::End` counted; vertex-before-edge order removed; `runs_along` branch removed; `place_param` Inside check removed; cone height removed; lone-vertex prefilter disabled (cost only); run at 1x or 100x the escalation.
12. **Deviation: partly falsified.** The `Exhausted` refusal is typed, but its words are wrong on a plane (m4). The filing's last sentence is stale: SCALAR's row no longer waits on it, and the two scalars do not read alike (M1, and the gap).
13. **README paragraph: held**, and I saw no ratified decision changed. "There is one meeting with the crossing" overstates until M2 is settled.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 in part: `face_reading.rs` end to end, not `reduce.rs`.

- **S1 (Q1), sure.** The pass and the containment door disagreeing about a point is a kernel fault in `spline_face` ("never a frontier") and an `Unsupported` refusal in `trim_side` (`MEETING_OFF_THE_TRIM`). One contradiction, two standings.
- **S2 (Q5), likely.** `store.rs`, `Stored::near`: "A point of the span outside it ... is farther than the escalation from any feature within the band of the surface" is false as written. The curve can come back to the surface beyond the run.
- **S3 (Q4), sure.** M3 and m7 are one class: a premise deleted while its citations stay. I grepped the deleted symbols over `crates`, `docs`, `work`, `scripts`, `.config`; a paraphrase would escape that.
- **S4 (Q3), sure.** The `Interval` rows cover the one-edge table only, never two edges or the wall.
- **S5 (Q1), unsure.** `boundary_near`, `ball_clear_at` and `run_clear_of_boundary` each walk the boundary against a ball around a run, with different handling of a member read in band.
- **S6 (Q7), likely.** `trim_side` is about 140 lines with four exits that build `Placed`; the fallback missing its sibling's check is what that shape invites.
- **S7 (Q2), unsure.** The `// bounds: driver ... touch reading, carrying the bound to call Walk` marker is copied onto `trim_side` and `boundary_near`, neither of which calls `Walk`.

## Executed

- At the head: selected `topo` rows (crossing, planar-lane, arc-end) at ε 1e-6, 1e-9, 1e-12. Two runs finished with only n10 red; the 1e-12 run hit my 100 s limit with no other red. `boolean::reduce` + `boolean::face_reading`: 177 pass.
- `geom-core` `solved` and `geom-brep` stretch/store/door-reach rows: pass.
- `sweep` tilted-rod and equal-rod bodies: 16 pass at each of the three ε.
- `editor-core` `every_predicate_a_subtract_logs_has_words_or_a_reason`: pass. `cover-kind-match` and `reader-door-catches`: exit 0. I saw no red in the full gate log.
- 17 switched mutants on the bearing rows; nine of them also on the wider 177. Switches are not on the pushed branch.
- **Not finished or not run:** the full `topo` `boolean`/`contain` run, stopped at 738 passes with only n10 red; full suites, tour, wild, wall time, the 1 km oracle (the author's); any dual; a rational spline; `scripts/doc-gate.sh` itself; a build of main.

## Deviations

- Disclosed, `Exhausted` at `Interval`: filed and acceptable; the filing's last sentence needs correcting.
- Disclosed, `joined_on_face` left alone: right, per the re-scope.
- Silent: the fixture widened 80-fold and the arc-end pose's new answer (m5). Both look right; they owe a line in the body.
