# Review B of PR 11050 at 036e4bcfc8

**Verdict: NOT-MERGEABLE-AS-IS.** 1 MAJOR, 5 MINOR, 4 NOTE.

The cure for lost meetings is real. With polishes at random places main lost 95 meetings and this head lost none. On the folds main lost 138 of 16,000 readings with the walk's own steps, and this head lost none. I found no wrong certificate over a box.

But the head now refuses a whole class of clean poses that main answers in both orders. The body claims the opposite about its refusals. The likely repair is small.

**Rows:** branch `attempts/review-strayed-b` at d1c5a85522, file `crates/geom-brep/src/curve_pair/review_strayed_b_rows.rs`, 4 rows, plain commit. I ran all four on both sides: three are red on this head and green on main, and the fold row is the reverse.

## Correctness findings

### MAJOR 1. A clean end on a creased spline's interior knot is refused in both orders
`walk.rs:938-965` (`strayed`) and `walk.rs:1805` (`past`). DEMONSTRATED. Main does not have it.

**Pose.**
- The polyline (-0.3,-0.4), (0,0), (0.4,-0.3) with its knot at 0.3, against the x axis over `(0, 1)`.
- The corner is square and nothing is near the band.
- Main reads `Ok`, 1 meeting, in both orders.
- This head reads `Unsettled(Meter { OneStretch })`, 1 found, in both orders.

**How often.**
- 2,000 draws each at degree 1, 2 and 3, for a square corner, a shallow corner and a corner of 0.01 rad, in both orders.
- Main answers 36,000 of 36,000 and this head answers 0.
- The result is the same at 1e-6 and at 1.37e-12.

**A smooth curve is hit too.**
- The nine-point NURBS circle has doubled knots that read as creases.
- A spoke that ends at its quadrant refuses with the circle over `(0.03, 0.71)`. It is answered over `(0.1, 0.4)`, so it depends on where the cuts fall.

**Cause.**
- At a crease no window proves a basin and `|C″|` has no bound, so only `g + z + 2·span` is left.
- Cutting ends once a reach is not proved past 10 ε. A piece that straddles the crease then has a span of up to about 20 ε, where the proof needs less than about 4.5 ε.
- The other proof (no two points within the zero) cannot hold, because the pieces hold the meeting.

**What a finer cut does.** I let the cut run on to an eighth of that size, as a local mutant only. It answers 97.7 to 98.6 % of the same draws, and the corner and spoke rows go green. It is not a full cure.

**In general draws** (line, circle, ellipse, spiric and graph spline against splines of degree 1 to 5, creased, rational and looped, with ends beside crossings; 148,652 readings at 1e-9):

| | count |
|---|---|
| answered on main, refused here | 2,783 readings |
| refused on main, answered here | 30 readings |
| poses main answers in both orders and this head refuses in at least one | 1,055 |

- I sorted 635 of those 1,055 poses: 528 have a crease and 107 do not. The six uncreased ones I opened had a near-zero speed or sub-micron size.
- My draws make creases common, so these rates are not product rates.
- I did not reach this through a body.

**The body.**
- It says "Main refuses each of the 11 in the other order of the same pair". That holds for its own draw at most.
- It does say that its draws held no crease.
- The last PR comment reported seven such refusals on creased splines and asked for the body to say so. The body does not.

Rows: `a_line_ending_at_a_splines_corner_meets_it_there`, `a_spoke_ending_at_a_nine_point_circles_quadrant_meets_it_there`.

### MINOR 1. A pair that does not move can never close over a box
`curve_pair.rs:1365` (`answers_for`), `curve_pair.rs:840` (`one_member`). DEMONSTRATED. Main does not have it.

- **Pose:** the body's own line on the ellipse, lean 0.01, held still at p = -0.8 ε.
- `f64` reads one meeting with nothing open. `Interval` at the same single pose reads one meeting with one escalation. Main closes it.
- The charge goes by the scalar's type, so cutting the box finer never helps. Every leaf that reads such a still pair stays open.
- In general draws, 2 still poses in both orders (4 of 313 still readings that are clean at `f64`) no longer close.
- The body and `work/attempts/a-found-meetings-ring-charges-…` count the cost for moving boxes only. Neither says that no cut settles a still pair.

Row: `a_still_pair_closes_over_a_box_as_it_does_at_its_value`.

### MINOR 2. "Rows, each red without its cure" is not true of two rows
DEMONSTRATED by switching off each part of the cure.

| part put back | rows of the PR that go red |
|---|---|
| `strayed` never asked | `a_pair_snapped_to_an_end_elsewhere…` only; **`a_wild_polished_place_loses_no_second_meeting` stays green** |
| both-points rule | `a_found_meeting_stands_for_no_pair…` only |
| charge for a member's place | **none**; `a_ring_is_open_where_a_members_pair_may_leave_it` stays green |
| `strayed` and both points | the wild row, and the two above |
| charge and both points | `a_ring_is_open…`, and `a_found_meeting…` |
| fallback to the pair before the snap | `a_pair_snapped…` |
| every scalar charged | `a_ring_is_open…`, `a_box_is_not_one_member…`, and main's `kind_rows::two_crossings_in_one_ring_are_undecided` |
| held refusal asked about one point | `a_found_meeting_stands…` |
| bend proof | `a_corner_past…`, and main's `a_stops_pair_at_no_angle_has_no_tangent` |
| run proof (`2·span`) | `a_pair_snapped…` |
| **refusal of a strayed pair at the band's size dropped** | **none** |
| **no finer cut, refuse at once** | **none** |
| **pieces-hold-no-meeting proof** | **none** |
| the pair's own gap left out of the bound | none |
| main's halving order | none |

- The wild row is in the PR's slow list. I ran it at the default effort only (480 readings, not 9,600).
- The dropped refusal is the serious gap. With it gone, 159 of 8,000 folds lose their crossing and every row of the PR passes. My fold row goes red there, and also with `strayed` off.
- A pose that needs the charge alone: a circle of radius 1.1580350187, a line leaning 1.665e-4 and -1.571e-4 out of plane, the radius boxed `[0, 7.07e-10]`. Main and the no-charge mutant close it beside a member that refuses. This head leaves it open.

### MINOR 3. The body says no wrong answer is known from the walk's own steps. One is
DEMONSTRATED. `second_fold 1e-9 0 8000` loses 138 of 16,000 readings on main and 0 here. The PR's own comments reported it and suggested a row, but neither the body nor the rows took it up. The tracker row's "no pose is known" is stale as well.

Row: `a_fold_beside_a_shared_start_loses_no_crossing`.

### MINOR 4. The document row cannot see this change
`a_block_ending_on_a_drums_rim…::no_leaf_certifies_beside_a_member_that_refuses`. BY-INSPECTION. By the body's own account, main refuses all 18 boxes and other readings hold the leaf open whatever `meet` answers. So it is a 28 s row that is green with and without the cure. The body is open about this.

### MINOR 5. A refusal can now list fewer meetings than main's
DEMONSTRATED at `meet` only. This happened in at least 54 readings that refuse on both sides.
- `loft/stacking.rs` `arc_pair_meets` reads a refusal's found meetings, and with none it answers "does not meet".
- `census/one_carrier.rs` reads an empty list as undecided.
- I did not drive either caller to a changed body.

### NOTES
1. **A meeting inside both spans, exactly at a crease**, refuses on both sides (`PolishRead::Placed`), so it is not this PR's.
2. **The proof in `strayed` is sound as far as I read it.** The straight-line part, `A·w²/8` with `w ≤ 2·half(out_to)`, and the `2·span` form all hold, and `g + z` is generous. I found no pair wrongly taken for a meeting.
3. **`Found::offer` for a closed form's root**: BY-INSPECTION enough. Every caller that hands it no window gives an end, a witness or a solved root, and over a box that point's enclosure holds each member's root.
4. **"Left" members.** In 529 closed boxes a member gives the same answer with an undecided reading beside it. `members.rs` says that is no wrong certificate, and main does it as often.

## The claims

| claim | result |
|---|---|
| Random polishes lose no meeting | held: 0 of 84,906 readings here, 95 on main |
| Folds lose none | held: 0 of 16,000 here, 138 on main; all of them refuse here |
| Two crossings from inside the band to 300 ε apart | held: same as main, 12,000 draws drawn, and under 3 random-polish seeds |
| `f64`: no lost meeting on the kinds not drawn | held. Seven readings at 1e-9 (six poses) were flagged on each side. I opened four of the poses and read them as one stretch. One more at 1.37e-12 is the same on main |
| Main refuses the newly refused pairs in the other order | **broken** (MAJOR 1) |
| Boxes: no member differs or refuses | held at 1e-9 (31,444 + 15,391 boxes read) and 1.37e-12: 17,649 closed with all alike, 0 wrong, 0 refusing. Nine kinds of motion, with box ends set by bisection where the answer turns. Main has 4 refusing |
| A dual reads its value's own pair | held on the poses drawn (every seventh, three values) |
| Cutting finer ends | held: the budget of 4,096 pieces bounds it. Worst reading 136 ms here, 173 ms on main, optimised |
| Time | 889 s against 839 s in `meet` on my draws, about 6 % more, on a shared machine |
| Ordinary boxes close as before | roughly: 81 of 13,477 that main closes stay open here, 73 of them with members that agree |
| Each row red without its cure | **broken** (MINOR 2) |
| No wrong answer from the walk's own steps | **broken** (MINOR 3) |
| The two tests with smaller pieces still test what they did | held by reading: they still pin the snap and the margins, on pieces chosen to sit at the snapped place |
| The body's 144,000 and 72,000 tables, the aimed ellipse draws, driven leaves, suites, clippy, gates | not checked |

**Departures from the tracker row.** It asks that both meetings be read or refused at every seed, and that holds. Its text is stale, and the body says it is left to SHELL.

## Ratings
- **Idiom and structure: 3.** The rule is clear, but it runs through three parallel channels (`held`, `strayed`, the ring) and a placeholder field.
- **Test quality: 2.** Five parts of the cure can be removed with no row going red, one of them the refusal that prevents the loss.
- **Honesty of docs and comments: 3.** The body is candid about its limits, but three claims are false and two of those had been answered in its own comments.

## Style
Questions exercised: Q1 to Q8. The first three matter most.

1. **`strays` and `strayed` are two ideas under one name** (sure). `WindowBound::strays` and `Along::strays` are how far a member's pair can lie. `walk::strayed` and `Found::strayed` are whether a pair belongs to other pieces.
2. **`WindowBound::strays` is a placeholder until overwritten** (sure). `polish.rs` `bound` sets `+∞`, and `walk::window` and `Polish::closest` replace it. A caller that forgets gets an open ring and no error. This is an invariant held by convention.
3. **The walk's module docs are now behind the code** (sure). They still say that pieces stop at the floor or the band, and that "every piece the walk does not clear ends at such a pair". Neither the finer cut nor `OneStretch` is mentioned.
4. **`Found::strayed` is a second refusal channel beside `held`** (likely). `finish` joins it last, by hand.
5. **`Seat` nearly repeats `Pair`** (likely). Its `Option` stands for "one point or two", and `distance_to` branches on it.
6. **`answers_for` asks the ring's question a second time** (likely). It recomputes the same distance and wraps it in a `k_stats::step` whose reason is a sentence.
7. **`one_member` infers a property of the scalar from whether a hull is finite** (likely). It reads as a trick, and a named property on the scalar would say it.
8. **Repeated work** (sure). `window_span` and the pair's gap are each computed in `window` and again in `strayed`. `strays` is computed for point scalars that never use it.
9. **`Along::strays` and `Along::beside` are two readers of one bound on one predicate**, differing only in what they record (likely).
10. **The loop over two `&dyn Fn` closures in `read_polished`** is awkward for "try the snapped pair, then the polished one" (likely).
11. **`docs/predicate-dimension-audit.md` F35 names only `strayed`** (sure). It leaves out the both-points rule and the charge over a box.
12. **The new rule has no clause on geom-brep's README** (unsure). I searched that page only for the ring and for polished pairs.
13. **Unwrapped lines** in the docs of `ring` and at the head of `polish.rs` (sure, trivial).

## What I ran
- The 562 `curve_pair` tests on the head: all pass.
- The parts put back one at a time over 222 rows, and in combination over 91. Four of the single cases ran only on the smaller set or were repeated there.
- The `f64` draws at 1e-9. A smaller set at 1e-6 and 1.37e-12, about 36,000 readings a side: no loss at 1e-6, and the one noted above at 1.37e-12.

**Not run:**
- `topo`, `sweep` and `editor-core`, any body-level pose, clippy, the gates and the merge with today's main.
- The box draws at 1e-6 stopped early, on a fixture of mine that made a negative radius. The box draws at the symbolic scalar were killed after about 60 poses. So the symbolic scalar is covered only by the PR's own rows.

**Isolation.** One listing of the shared parent directory showed the names of my partner's directories. Process listings showed a build command waiting on the shared lock, probably theirs. I opened nothing of theirs.

**Cleanup.** My target directories and my main worktree are removed. The review worktree is back at the frozen head and clean.
