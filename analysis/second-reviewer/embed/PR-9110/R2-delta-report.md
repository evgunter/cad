DELTA REVIEW — PR 9110 `embed/corner-order-up` @ 1e4d94b636 (delta from 79b73784fd; unit changes 79b73784fd..5e72accc07 + the remerge-diffs of db7efda815 and 1e4d94b636)
Probe branch `embed/corner-order-up-review-b6b71a` @ 03cefc3e50 (scripts only: review/corner-order-up/mutate2.py and instrument2.py; no PR).

## Verdict: APPROVE
No MAJOR, and no MINOR in the code. Every TAKEN item is done at its site. Every mutant I re-ran goes red on the body's named rows, and both stated survivors are equivalent by inspection, backed by measurement. Two doc NOTEs remain (unit row's Reach, and one sentence of the body's Reach).

## Findings by claim
1 HELD, each item:
  - Item 1, `no_speed` at leaves_curve: equivalent, confirmed.
    - On a periodic chart, reading_in's lean guard gives a straight angle no Curve reading.
    - The cylinder's `OnShared::Alone` path does reach leaves_curve, but graph_read ignores its Face there: `runs_on` → curve_onward.
    - A plane's speed is 1.
    - Measured: every leaves_curve order-two let-through in the support-face and barrel rows has m/u ∈ {1, 1+1e−15}. No other value occurs.
  - Item 4: bend (`…_CORNER_BEND`), straight angle and line_away (`…_CORNER_STRAIGHT`), τ_a and advances (`…_COLUMN`), and rate (`…_DEPARTS`) all go through `enclosure_sign_as`. Each site constant's doc says what sign it reads.
  - Item 5:
    - `straight_angle` is one function, used by all three readers.
    - η′/η″ is one type (`OverGraph::rate/bend`; a straight edge is h″ = 0).
    - The lap fold is one `laps`, via `derivative`.
    - present_wall's Jet is gone.
    - Each lever is explained at its site.
  - Item 7: `at = τ_b/τ_a(th.t) + g″(ts)·gap`, with gap = other end's column − `Ends::along(th.t)`, both enclosures. This is a true enclosure by the mean value theorem *provided* the other end's column lies in ts's columns. The OverGraph doc asserts that ("both points in the columns") and nothing checks it. NOTE: the effect is bounded by |g″|·ε. `the_rate_at_the_vertex_is_read_at_the_other_edges_end` pins it: red under `no_gap_term` and under `guard_rate`.
  - Item 8:
    - The 0.99/1.01 rows hold, from both ends, across a decade either side.
    - The not-summed row is red under my `sum_gap` (lever scaled by z/(z−gap) in leaves_line).
    - The tight row is per-piece, and a zero axis is exactly [0, 0] at both scalars.
  - Items 3, 6 and 10 are done.
2 HELD (filing accurate).
  - Bounded attempt: I checked the builders existing must-refuse rows use:
    - `topo::graft_disjoint`: a second solid shares nothing, so it is decided by distance (cf. `a_copy_pushed_through_a_tangent_joint_crosses`);
    - `mirror_body`: tier 3 refuses it first;
    - profile validation refuses a self-crossing sketch.
  - None reaches a corner reader, and I built no body. The filing's four accounts match what I saw.
  - Band P3 is right (README: "a guard that cannot go red is P3"). It is filed under EMBED, the right program.
  - Re-run on head (topo lib, injective + order_two, 622 rows):
    - `flip_side`, my definition (bend sign swapped, least = −hi): 24 red, a superset containing all 16 the body names.
    - `no_depth`: the 5 named depth rows red, plus `order_two::rows::the_depth_is_the_squared_rate…`.
3 HELD. The off switch is `bends_onto_face` refusing at its top (env-gated). Opt 0, alone, on/off:
  | row | on / off | let-throughs (on) | worst depth | least bend |
  | witness | PASS / red at :577, Uncertified across 20v1 (as the doc says) | 8 | 6e−323 m | 0.09996 |
  | barrel | PASS / PASS | 8,104 (matches body) | 6e−25 | ≥ 0.022 |
  | `a_support_face_c1_through_a_vertex_is_embedded_at_its_tangent_joints` | PASS / PASS | 1,799 | 2e−25 | ≥ 0.041 |
  | `an_l_plates_filleted_run_is_embedded_in_every_pose` | PASS / PASS | 216 | — | — |
  | `every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose` | PASS / PASS | 3,786 (matches) | 4e−24 | ≥ 0.14 |
  | `the_rounded_octagon_holds_at_both_scalars_in_every_pose` | PASS / PASS | 4,330 (matches) | — | ≥ 0.18 |
  | my body probe (slot, L plate reflex corner, rounded hole, filleted L plate; f64 + Interval; 3 poses) | PASS / PASS | 584 | — | — |
  - Main's twisted loft, `a_twisted_loft_holds_along_its_seams_at_both_scalars`: PASS on head. It asks f64 and Interval and asserts the receipts equal. No walk is let through, so the reading does not touch it.
  - topo + geom-brep `--profile ci`, head: 7999/7999.
4 HELD. Each mutant red by the body's row name:
  - no_onward_both → the cusp row + `a_horn_of_two_circles…`;
  - far_not_negated (plane, `1−2vx` at the far end) → `a_line_between_two_tangent_arcs…`;
  - its chart twin → `a_short_rim_between_two_tangent_curves…`;
  - no_gap_term → `the_rate_at_the_vertex…`;
  - guard_rate → `the_rate_at_the_vertex…`;
  - sum_gap → `the_depth_is_not_summed…`;
  - speed_nonneg → `order_two::rows::the_depth_is…`.
  Survivors:
  - no_speed at leaves_curve: equivalent (item 1 above).
  - `guard_s_v`: equivalent by inspection. graph_read checks th.t lies in the run's params before building ts. rate_box is isotone at Interval for the closed forms (pinned by `the_rate_box_at_a_point_lies_in_the_box…`). So τ_a(th.t) ⊆ τ_a(ts), and the sign cannot differ.
  - I built no killing row for either. Neither can turn a body `Embedded`.
5 HELD.
  - Census `--run-ignored all --ignore-default-filter`: 5/5 PASS on clean head.
  - Pins: injective.rs 366/142 (main 5de68847c5: 363/142, so +3 reads and no ask); order_two.rs 2/2.
  - The three reads: `bend.lo()` after BEND decided Positive (certified), and second_rate's `row_t.lo()/hi()`. This matches the body.
  - No new read compares an enclosure's ends un-asked. depth_within reads `first` after `is_certified()`.
6 HELD, with two NOTEs.
  - The readers' docs cover both orders (leaving, leaves_curve, leaves_line incl. `line_away`); `Leaves::Face` and present_corner step 1 are corrected.
  - bends_onto_face's doc carries the Taylor bound, r at a point, b least over the piece, units, and the speed as an upper bound.
  - order_two.rs states the caller contract and refuses a speed ≤ 0 (row).
  - Halving, Two defensive guards and the witness check against code and rows. I did not trace the radius-2 case; the row's doc states the same account.
  - NOTE: the unit row's "Built and measured" Reach still reads "topo: 18 walks on 13 rows … 19,400 on 14, on the same head". The body's own re-measure on db7efda815 is 48 on 23 and 19,409 on 14.
  - NOTE: the body's Reach says "the curve readers' order two is asked on a plane or a cylinder". That is true of `leaving` (the radius-10 row), but for leaves_curve it contradicts the mutant list's "only a plane reaches it".
7 HELD.
  - db7efda815: the leaving doc keeps widths' first-order paragraph followed by this unit's "At a straight angle" paragraph.
  - geom-brep's re-export list holds NoSecondRate, RowImage and RowCertificate (the union).
  - Census conflicts resolved to the recount.
  - 1e4d94b636: injective.rs merged without conflict.
  - The lens far end still gives line_away None (`_ if c.lens => None`), and the notch arm reads only `Leaves::Reflex`, which order two never returns.
8 HELD.
  - Arc rim P4 with a Band paragraph. The G1 filing stays P3 with its sentence. The must-refuse filing is P3, EMBED.
  - The sweep's blind spot holds: the reading's own signs now sit at named sites, so a site-keyed sweep sees them.
  - I did not re-measure the G1 filing's counts.
9 HELD. The NOT TAKEN reasons still hold:
  - the arc-rim filing still carries the form;
  - graph_jet is subsumed by OverGraph;
  - the body's traced tour at 1e-12 shows 0 let-throughs.

## Style (delta only; Q1, Q2, Q3, Q5 and Q7 exercised on every changed hunk)
- injective.rs `ChartCurve::laps(t, shifted: bool, read)`: a bool flag selects "point" vs "derivative" semantics in one fold. Two thin callers already exist (`raw`, `derivative`), so the flag leaks a distinction a type or two functions would carry. — likely
- `OverGraph.at`: the field shares its name with the free fn `at()` used in the same expressions (`self.at * ha` beside `at(side * sign)`). — likely
- `line_away` is still `Option<f64>`, a sign carried as ±1.0:
  - leaves_line turns it back into a `Sign` by an `if w > 0.0` ladder;
  - OverGraph::of turns a `Sign` into ±1.0;
  - the far corner negates the f64.
  `Option<Sign>` end to end would remove two conversions. — likely
- leaves_curve keeps two onward tests: `straight_angle` at t_v, and `on == Some(onward)` per piece at `…_COLUMN`. The body calls them each other's guard (no_onward_both). "One test for all three readers" is true of the function, not of the reader. — unsure
- leaves_curve's gap calls `shifted(start, k)` twice in one expression. — sure (trivial)
- `leaving(.., order_two: Option<(Jet, Sign)>)`: one caller (present_wall via leaves_graph) always passes None. Fine, but an Option standing in for "which reader" is the shape item 5 removed elsewhere. — unsure
- The body's Cost says the barrel is "about 8% slower, the cause not isolated". That is a measured claim with neither a guard nor a schedule (Q6). My opt-0 barrel timing gave on 477 s / off 475 s, so the reading itself costs ~nothing there. — unsure

## Rubric
- Idiom and structure: 4. One straight_angle, one OverGraph, one lap fold, named sites; the residue is the bool-flag fold and the f64 sign.
- Test quality: 4. Every named mutant red by row; threshold, lever (three radii), far-corner and gap rows. The must-refuse body remains a filed gap.
- Doc and comment honesty: 4. The site argument is complete and the reader docs cover both orders; the unit row's Reach is stale and one Reach sentence is loose.

## Executed vs read
Executed on 1e4d94b636 (opt 0):
- topo + geom-brep 7999/7999;
- 11 mutants (flip_side, no_depth, no_onward_both, far_not_negated plane + chart, no_gap_term, guard_rate, speed_nonneg, sum_gap, no_speed at leaves_curve, guard_s_v), each built and reverted, tree diffed clean;
- the census;
- 8 sweep rows on/off with an env-gated off switch and let-through log (scripts on the probe branch).
Read: the fix brief, the PR body, the whole unit diff (injective.rs, order_two.rs, rate_rows.rs, census, work files), and both remerge-diffs.
Not done: the tour, the full sweep census, a trace of the radius-2 case, and a must-refuse body built.
Wall clock: ~1h25 (00:52–02:17 UTC).
