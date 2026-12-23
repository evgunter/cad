# Review of PR 10121 at `88a9fb1d6` (reviewer A)

**Verdict: NOT-MERGEABLE-AS-IS.** The planar walk is sound as far as I could push it. Outside it, two answered sides are false, and `Together` and the known point's floor are false on simple poses. Each has a red row.

Probes: branch `lever/corner-side-review-a` (`a27dc4f1a`), file `crates/geom-brep/src/claim/edge/rows/review_a.rs`. It is the head plus that file and its `mod` line. At this commit 8 rows are red (named below), 5 pass and 1 is ignored (the timing). I did not see the other review.

## Findings

**MAJOR 1. A closed edge that leaves by its stop reads the wrong side.** `carrier_distance::departed`, reached through `edge_side`. DEMONSTRATED: `a_closed_circle_reads_one_side_from_either_end`.
- Pose: on the unit sphere, a full circle of radius 1/2 leaves an equator arc 0.050 to 0.089 rad above it, crosses it soon after, and lies below for the rest of its turn.
- Stored from its start it reads above every time. Stored from its stop, 11 of 40 tilts read below. In the 0.05 rad pose it stands about 7e-4 m above first.
- Cause: the joint is one meeting, labelled `End(Start)`, so `own` is false for a departure from the stop. When the last bits sort that root at the other end of the list, `held` puts it at `t0` and the first entry, taken as `next`, is `t0`. The stretch then runs the whole turn over the real crossing, and its middle is sampled.
- The random search hits it on planes, cylinders and tori too. In 12,000 poses there were 58 wrong lines (up to two per pose). The 36 that were printed were all closed edges leaving by their stop; the other 22 were cut from the output.
- By reading, this part of `departure` is older than the PR, and topo's `wall_side` and `departure_code` call it today. The new docs ("every point of it from the end to there is on `side` or Zero") and claim 7 rest on it.

**MAJOR 2. `Together` is given for arcs that part by 1.28 m.** `edge_side` with `far_distance` and `stated_apart`. DEMONSTRATED: `arcs_past_a_half_turn_are_not_together_past_the_shorters_end`.
- Two arcs of one unit circle, 300° and 200°, both reach the diameter, so "shorter" is a tie. The 300° arc is read whole and called together with an edge that ended at 200°. Its points are up to 1.28 m from that edge; 350° against 185° gives 1.38 m.
- `Together`'s doc says every point is within the zero "of the other". Reach from the point does not say where both run once an arc passes half a turn. The README's "as far as the lesser of their two far distances" has the same hole, so the text may need a word too.

**MAJOR 3. The wall lane answers about the wall, not the edge.** `against_wall`. Its square test is at the point only, and it accepts a cosine of 1/2.
- *False `Together`.* DEMONSTRATED: `a_cut_past_the_zero_down_a_cone_...`, a 45° cone's rim and a cut 1.32e-9 off it at ε = 1e-9. Also `a_curve_leaving_a_line_up_a_saddle_...`: on `z = kxy`, a curve leaving the x axis is together with it at 1.27ε (k = 1), 2.85ε (k = 3) and 9.0ε (k = 10).
- *False side.* DEMONSTRATED: `a_face_that_turns_past_the_wall_reads_no_false_side`. The face's normal turns past 90° along a straight edge. The curve stays on the edge's left on the face and is read `Clear`, right. This one is a contrived face; the cone is not.
- The README asks that the wall be "shown to cut the face squarely enough". Nothing shows it away from the point, and the door is handed one normal and no face.

**MAJOR 4. `SomeNonzero`'s floor is not a bound on the distance from the edge.** `clear` and `nothing_nearer`. DEMONSTRATED: `the_floor_is_of_the_edge_that_comes_back`.
- The floor is the distance from the strand that leaves the point. `nothing_nearer` checks only that the rest is past the band, and does not lower the floor.
- A straight edge at 30° against a smooth hairpin that comes back 12e-9 from the known point: floor 0.25, true distance 1.2e-8. That is wrong by a factor of 2e7.
- With the return strand at height 0.2, the part crosses the other edge before the known point, and `AllOnSideOrZero` is still claimed over it. The corner's side is right in all four poses.

**MINOR 5. In the planar lane `Together` ignores the offset along the normal.** `off_plane` and `walk`. DEMONSTRATED: `edges_a_zero_either_side_of_their_plane_...`. Two splines at ±0.95ε from the plane and 0.9ε apart in it are together at 2.10ε.

**MINOR 6. One refusal is misnamed, and the body's four classes are not all.** DEMONSTRATED: `a_smooth_edge_back_beside_the_known_point_refuses`. An edge that comes back 5ε from the known point refuses `Unread(Unsettled)`, though that number lies in the band. "The other edge comes back by the known point" is a fifth class. A cusp at the point (`Unread::Direction`) is a sixth, BY-INSPECTION, and has no row.

**MINOR 7. The rows miss real faults.** DEMONSTRATED: I planted 15 and the PR's `claim::` and `wall_rows` rows (fuzz effort 3) caught 5. Two survivors change answers, and my rows catch them:
- `first_out` always returns the whole edge: caught by `a_longer_edge_is_cut_where_the_rim_ends`;
- `apart` ignores the bend: caught by `a_bend_within_the_band_of_the_point_is_not_apart`.

Eight more survived the PR's rows. I have no pose that shows they matter, so any may be equivalent or redundant:
- `nothing_nearer`'s `3` made `3000`;
- `stated_apart` without its between-stations term;
- the square test at 0 in place of 1/2, on the left-hand side;
- `range` without its slack test;
- `range` without its `κ·d ≤ 1/2` test;
- half the skipped stretch unread;
- `whole` always true;
- pieces of the one-sided run accepted on their middle alone.

I ran those eight against my probes too, at fuzz effort 2. None turned a passing row red.

**MINOR 8. A run count in the body does not add up.** "1,200 pairs passed at effort 20" and "24 per run": `scaled(24)` at effort 20 is 480. DEMONSTRATED by the source.

**NOTE 9.** "From the same part" in `edge_side`'s doc is false on a tie in reach: two mirrored splines swapped gave known points 1.2e-6 apart. The sides still agree. I dropped this row.

**NOTE 10.** Where the skipped stretch stands past the band, `departed` gives `InBand(None)`. Topo's `wall_side` turns that into `Ok(None)`, and `curve_side` then answers by `charged_side`, from the tangents. So that caller does not refuse. BY-INSPECTION; I built no body for it.

**NOTE 11.** The hosted `gate ok` on this head is green with every test and lint job *skipped* (the PR is a draft). It is no evidence for the merge.

## Claims

1. **Broken** (MAJOR 1, 3). In one plane it held: 1,800 random pairs at ε 1e-6, 1e-9 and 1e-12, in any seat, storage and order, scale 1e-3 to 30, start offsets up to 0.9ε, full circles, ellipses from anywhere, creased splines. One pair at 1e-12 had a floor 2e-14 above the sampled distance. I took that for rounding at that scale and widened the row's allowance to 1e-13.
2. **Broken** (MAJOR 2, 3; MINOR 5). `stated_apart`'s between-stations bound is right by derivation.
3. **Held.** The geometry of `apart`'s proof checks, and so does the hook of radius 11ε. `Apart` covers only the run it reads: a half circle leaving a line squarely lands on it later, so "from the point on" in `EdgeSide::Apart`'s doc says too much.
4. **Held.** I rederived the second derivative, the factor 2 on the foot's speed and `κ·along²`. Sampling was indirect, through the search.
5. **Held for its question** (nothing within the band), broken for the floor (MAJOR 4).
6. **Broken** (MAJOR 3). The cut held in the one pose I built.
7. **The fix is right where it acts.** In 12,000 random departures from planes, cylinders, spheres, tori and cones there was no wrong side except closed edges. **Not complete** (MAJOR 1). Of 54 refusals where one side stood clear first, 49 had a far end on the wrong side, which I take to be answers the old code got wrong. In the other 5 the far end was on the right side, so some may have been answered rightly before. I did not run the merge base. Who is moved: topo's `wall_side` and `departure_code`; no body was counted.
8. **By reading only: held.** The compile-fail docs and private fields close the types. I ran nothing of my own.
9. **Partly broken** (MINOR 6). Cost of a spent budget, optimised / unoptimised: two splines 0.31 s / 1.33 s; two ellipses 36 / 203 ms; two arcs 11 / 47 ms. The spline pair is over the 0.25 s limit if it becomes a fast row.
10. **By inspection: held.** 120 `Interval` pairs gave the `f64` side or a refusal. The dual lane was not run; its answers are on `T::Value` by type.
11. **Held.** Undoing the rename leaves only two row names differing. Both register entries match the source.
12. **Weak** (MINOR 7).
13. **Partly checked.** The gate as in NOTE 11, and MINOR 8. Four of the listed reds have files in `work/green/`; I did not check the rest. No suite was rerun.

## Deviations from the specification

- *Reported:* the classes of unread, short of MINOR 6.
- *Not reported:* squareness is shown at the point only (MAJOR 3); `Together` is not `AllZero` against the edge (MAJOR 2, 3; MINOR 5); the known point's floor (MAJOR 4).

## Scope and ergonomics

- The door is easy to call: two `EdgeRun`s, a normal and a band. `Clear` hands back what a caller needs.
- One normal cannot support a curved face. PR 2's callers have the face, and the wall lane needs it, or a bound on how far the normal turns over the part.
- Closed rims with one vertex are everyday bodies, so PR 2 will meet MAJOR 1.
- The boolean's callers hold edges of two bodies, which may cross, so MAJOR 4's crossing pose is reachable there.
- `Unsettled` covers a spent budget, a crease and a returning edge. A caller cannot tell them apart.

**Rows I would keep:** all but `the_budgets_cost`. The three searches run at effort 1 but were not timed against the 0.25 s limit, so they likely belong in the `ci` filter.

## Rubric

- Idiom and structure: **4**. Steering is kept apart from deciding, and the claims are types.
- Test quality: **3**. Good posed rows, but 10 of 15 faults survive, and the search leaves from the origin, by the start, in one plane.
- Doc and comment honesty: **3**. Candid on limits, but `Together`, the floor, `Apart` and "from the same part" promise more than holds.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 only as above. The two that matter most are marked *.

- ***Q1, `claim/edge.rs:405` `far_distance`** (likely). `extent.rs:1884` `edge_reach_bounds` already reads how far an edge reaches from a pivot, by samples from below and its cover from above. This is a second sampler with its own station count and search. Two answers to one question will drift.
- ***Q5, `claim/edge.rs:865` and `SomeNonzero::floor`** (sure). The type says "a bound from below on the point's distance"; the producer stores another number. The class is a claim type filled by a module that reads a stand-in (strand, wall, tangent line). I would look at each `Found` construction.
- **Q2, `claim/edge.rs:253`** (sure). "Antisymmetric ... from the same part" is an invariant that nothing holds. The code picks the first edge on a tie.
- **Q4, `carrier_distance.rs:1080`** (likely). `held` assumes each meeting belongs to one end. A closed span breaks that, and `on_span.end() == Some(from)` may be read the same way elsewhere. I did not sweep.
- **Q7, `departed`** (likely). It now runs about 190 lines with mutable `windows`, `start` and `skipped`, and `skipped` is read far from where it is set. A stretch type holding "from, proved or not" would make the unread part hard to forget.
- **Q3, `rows.rs` `a_spent_budget_refuses`** (sure). It asserts only `is_err()`, so any refusal passes, though its name says the budget. `an_edge_that_comes_back_...` does the same.
- **Q7, `edge_side`** (unsure). The lanes return a triple `(read, part, found)`, and the side is flipped in two places, for the wall and for the order. I had to work out each sign by hand.
- **Q2, module doc** (unsure). It says "exactly square to a plane one" and leaves the curved face's 60° allowance to the code. That is the number a reader most needs.
