# Review `q`: PR 9799 at frozen head `a52814f0f6a` (trim side asked of the curve against the edge)

**Verdict: NOT-MERGEABLE-AS-IS.** The order of the reading is the ruling's and the rows it ships go red where the body says. But step 2 takes every boundary meeting inside `Stored::near`'s run as "one meeting with the crossing", and the run can hold curve that is not joined to the crossing within the band of the surface (F1, a red row). Claim 2 is falsified; claim 6's second half is falsified (F2, a red row).

Rows: branch `scalar/review-trim-side-q` (commit `77df317f9`, on top of the frozen head, no trailers), two rows in `crates/topo/src/boolean/face_reading_rows.rs`, both RED at the head.

## Findings

**F1. MAJOR, DEMONSTRATED (red row). A crossing is read as a boundary meeting the curve reaches only by leaving the surface's band.**
- Row `a_crossing_is_not_read_as_a_meeting_past_a_dip_the_probes_step_over`. A line dips through the unit wall: enters at A, 0.226 mm above the bottom rim, inside the face; leaves at B on the rim, 0.468 mm along. Between them it is 2.1 escalations inside the wall (decided off it).
- With the slope chosen so `reach_toward`'s doubling probes land at 0.7 and 1.4 of the half chord, they step over the part deeper than twice the escalation. The run then holds B, and `trim_side` returns A as `OnEdge` at B's parameter and point (`p.z = 0`, 4.68e-4 m from A). With the probe at 0.3 of the half chord the same body reads `In` at A. Depths 2.05 and 2.1 escalations reproduce; 2.2, 3 and 6 do not with this tuning.
- Cause: `stretch.rs` `near_surface` is sound only for step 3 ("holds all of it, and may hold more"). `face_reading.rs` `trim_side` step 2 needs the converse, that everything in the run is joined to the crossing; nothing gives that. The same holds wherever the run is the whole span (a spindle, a spline surface, an undecided height).
- Unpinned as well: the mutant "run = whole span" stays GREEN over `boolean::face_reading`, `reduce::arc_end_rows` and `reduce::planar_lane_rows` (44 rows).
- Not settled: the end-to-end consequence. The meeting returned is a real meeting of the curve with the rim, and `span_verdict` splits there and the sweep re-reads the fragments, so A may be recovered on the second read. I did not run a body through the driver. What is certain is the reading's answer: wrong crossing, and dependent on where power-of-two probes fall.

**F2. MINOR, DEMONSTRATED (red row). The unread-member fallback answers where `f64` refuses "two places".**
- Row `an_interval_crossing_near_two_edges_of_the_trim_refuses_as_f64_does`. `beside_the_trim(spline, 0.5, Some(0.5))`: `f64` refuses `TWO_MEETINGS_OF_THE_TRIM`; `Interval` on the straight spline answers `edge`.
- Cause: the `for edge in &boundary.edges` loop in `trim_side` returns the first point that reads on a member, with no check against another member that is unread or met apart. The PR's own rule ("two such points decided apart cannot both be the crossing") is not applied there.

**F3. MINOR, DEMONSTRATED (probe, not kept as a row). After the split at the boundary meeting, a spline fragment refuses `Unsettled(Tangency)`.**
- #8145's example on the straight cubic, 0.5 zero bands over the edge: the whole span reads `edge` at t = 0.4000017. Re-read on the same face, the fragment before the meeting reads one `End`; the fragment after it reads `Unsettled(Tangency)`. At −0.5 over it is the fragment before that refuses. The line's fragments both read `End`; with the edge through the root (0 over) both spline fragments read `End`.
- So the split point 500 zero bands from the root leaves the spline door a fragment whose end is within the band of the plane with the root just outside it. Typed refusal, not a wrong answer. Whether the driver re-reads that fragment against this face on a real body is not settled; it bears on claim 5's first bullet and on the "it now builds" account.

**F4. MINOR, DEMONSTRATED (mutants green). Nine guarantees of the new code are unpinned.** Each mutant alone, same 44 rows, all GREEN:
- `boundary_near`'s ball not widened by the escalation;
- `boundary_near` dropping every `Isolated` vertex;
- `near_surface`'s `far` at one escalation instead of two;
- `near_surface`'s cone arm removed (no cone row reaches `trim_side`);
- `Stored::near` ignoring `over`;
- the vertex-before-edge preference in `met`;
- `Hit::End` meetings taken instead of ignored (claim 4 has no row);
- the `Place::Inside` check in the fallback;
- `runs_along` / `RUN_ALONG_THE_TRIM` removed.
- Red, as wanted: step 2 skipped (6 rows); step 3 at the point alone (3 rows); the two-meetings check off; the `beside` fallback off (the Interval row); the prefilter keeping nothing; the run cut to the candidates; `far` at half an escalation (only `arc_end_rows`); the ball's radius zeroed.

**F5. NOTE, DEMONSTRATED. `every_withdrawn_tolerance_stays_withdrawn` is red at the head and at the merge-base `c095f35b2` alike** (debug build, `offer_rows.rs:2027`, `transverse_frame_reach_past_tangency ... MarchRefuses(...): Pass`). Not this PR's. The brief's "the last commits are meant to fix" does not hold for it. `every_predicate_a_subtract_logs_has_words_or_a_reason` passes; `cover-kind-match.sh` and `reader-door-catches.sh` pass (run with `GATE_BASE` unset, so no count was compared).

**F6. NOTE, BY-INSPECTION. The `cpair` filing's last sentence is stale with this PR**: "an `Interval` run and an `f64` run read a crossing on a trim edge the same way, and today both do". After this PR they differ in the gap (the row allows `Exhausted`) and in F2.

**F7. NOTE, BY-INSPECTION. `speed_range(carrier).1` is not a bound for a rational spline at `f64`** (`geom/src/carrier_speed.rs` says so: "not a bound at extreme weights"). `boundary_near`'s ball and `reach_toward`'s step both use it. Existing caveat, newly load-bearing for a prefilter that may only drop what cannot matter.

## Claims

1. **Order: held.** Read in `trim_side`; no sine-bearing length decides. A point whose own placement escalates still goes to step 2, and returns that escalation where the pass shows it apart.
2. **The run holds what it must: falsified for step 2 (F1).** It does hold every candidate and all joined curve (the end is always a probed far point or the span's end, also after bisection). The cone arm is sound: `ρcosα − |h|sinα` is no more than the distance to either nappe. `over`, the cone and the no-distance surfaces have no row (F4). `Interval` and dual: by inspection only.
3. **Prefilter: held by inspection**, with F7 and two unpinned parts (F4). A run whose middle is far from its ends is inside the ball.
4. **Run end vs span end: held by inspection, unpinned (F4).** A run end short of the span's end is a point decided past twice the escalation from the surface, so no member is met there.
5. **Split point downstream: not settled.** F3 on the fragments; the other operand's agreement was read, not run.
6. **Two meetings: first half held** (row and mutant red). **The fallback: falsified (F2).**
7. **`beside` only finds a place: held.** Every use is followed by `on_member`.
8. **`spline_interior` at its own point: likely held, not executed.** It rests on `read_boundary` answering `Clear` over the whole edge and on the ruling's premise that the stored point is within the band of the surface.
9. **Deleted rows: no loss found beyond the ruling's own retirement of the reach.** The deleted row's mutant ("the meeting read with no reach") is now the code, by the ruling.
10. **What moved: not settled over the suites** (the author's measurement). From my probes, not listed in the body: F1's `In` → `OnEdge` at another crossing; F2's refusal → `edge` at `Interval`; escalations under the old reach-widened band that are now `In`/`Out` where the pass shows apart.
11. **Rows can go red: held for the two named; nine green mutants (F4).**
12. **Deviation honest: held**, with F6. `Unsettled(Exhausted)` rides `CrossWhy::Method`, the existing typed path.
13. **README paragraph: held.** It says what the code does; it inherits F1's "is one meeting with the crossing".

## Style
Questions exercised: Q1 (prose and constants grep over the touched files), Q2, Q3 (mutants), Q4, Q5, Q6, Q7. Q8 not done: I did not read `reduce.rs` or `face_reading.rs` end to end.

- `stretch.rs` `near_surface`, `store.rs` `Stored::near` (Q5, sure): both docs argue only the direction "holds all of it, and may hold more", while the one reader needs the other direction. The justification is long and correct for a property step 2 does not use.
- `face_reading.rs` `RUN_ALONG_THE_TRIM` (Q3/Q7, likely): where the span runs along a member, `beside` will normally find a point on it and the fallback answers at an arbitrary point of the shared run, so the refusal looks nearly unreachable; its mutant is green.
- `face_reading.rs` `on_member` (Q1, likely): a planar face's boundary meeting is placed by `curved_boundary_containment`, while its own point goes through the planar door in `place_meeting`. Two doors for one face's boundary.
- `stretch.rs` `reach_toward` under `curve_face_near_surface` (Q7, unsure): the bisection reads its last probes at the edge of what the band decides, by construction, and each is a logged decision. Now once per strict crossing that step 1 does not answer. I could not tell whether offers or the ε register read those margins.
- `face_reading.rs` `trim_side` (Q7, likely): `stored` is taken apart inside while the caller rebuilds `stored.window` afterwards; the fallback tests `span.place_param` though the pass ran on `near`. Two spans in one function, easy to cross.
- `face_reading.rs`, both new functions (Q2, unsure): the `// bounds: driver — 2026-07-29 (M5 PR 8)` line is copied verbatim onto code written in December.
- `face_reading_rows.rs` `beside_the_trim` (Q3, likely): the `at_edge` check allows the meeting a whole escalation from the edge along x, loose beside a row whose point is "at the edge, not at the root" 500 zero bands away; it would still catch that, but not a ten-band error.
- Class, not instance: F1 is "a conservative superset used as if it were the set". I would look at every other reader of a `Stretch::reach` or a window that then attributes what it finds inside to the meeting it started from, `walk_joined` first.

## Executed
- Built the head and the merge-base (`CARGO_INCREMENTAL=0`, targets outside the checkout).
- The PR's rows: the five `face_reading_rows` rows, `arc_end_rows`, the `planar_lane_rows` row, the circle row: green.
- Probes: the dip (six depth and tuning pairs); two edges at `f64` and `Interval`; the fragments after the split.
- 18 single mutants by an environment switch, each over 44 rows.
- The three earlier reds, and the withdrawn-tolerance row on the merge-base. `work.py lint` ok.
- Not executed: the whole suites, `demos/tour`, `demos/wild`, release timings, the exact oracle, any body through the public Boolean, hosted CI, the gates against a base, dual scalars, a spindle or cone fixture.

## Deviations
- Disclosed: `Exhausted` at `Interval` in the gap, filed (`work/cpair/...`): scheduled; fix F6's sentence.
- Silent: the fallback's missing two-meetings check (F2); the run's over-inclusion feeding step 2 (F1). Both owe a fix or a filed row before merge.
