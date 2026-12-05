(projected-spline-trims implementer) REPORT 1 of 2: THE MERGE PASS, FINDING 1, ITEMS 1 TO 16, THE DEPTH AND ITS ADDITIONS. (2 of 2 follows: the PR body's changed sections, verbatim.)

HEAD: 7ebb57406d45924de3f7f1c199fe402a86a85582, pushed, ls-remote agrees. No PR opened, no GitHub comment, no trailer. `run-gates.sh` exit 0, clippy clean, lint ok, slow-set selftest ok on it.

THE MERGE. Main at 1c22b9c7ec, 441 commits, one merge commit, NO conflicts. Reds on the merged tree: (a) seven, each red on 1c22b9c7ec alone (scratch worktree, 0 of 7 pass), none in a file I touch: geom-brep `…oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red`, `m5_pr7_ssi::a_rational_walls_plane_three_eps_off_its_edge_certifies_as_mid_wall`; geom `…a_foots_seed_is_read_only…`; geom-core `flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`, `sym_rule_f_rows::the_copysign_mint_sites_the_tree_holds_are_these`, `certified_endpoint_census` (main's lines: lift.rs, interval.rs, injective.rs; my speed.rs line is true: 52 reads, 13 asking); test-utils `hand_written_impl_census`. (b) none. (c) NONE.

WHAT RAN ON THE FINAL CODE (7d8748d4ff; the head adds tracker text only): geom-brep whole with slow set 3,275/3,277; geom+geom-core+test-utils 2,169/2,174; topo chart completion 13/13; 43 fast rows and the three searches at ε 1e-9, 1e-6, 1e-12, all pass; mesh whole with slow set 577/577 (NO golden, digest or pinned count moved); `spline_section_trims` 7/7 at 1e-6 and 7/7 at 1e-12; tour walls+teapot 36/36, tour clippy clean. Not run: the whole workspace, `sweep`, a body bounded by a one-span rational conic edge.

THE THREE TABLE ROWS, under the shipped reading: sphere, ball × donut (9.902, 5.037) against sampled (9.902, 5.037); torus, ball × donut (6.296, 12.66) against (6.281, 12.59); torus, the teapot (1.264, 6.378) against (0.162, 6.318). The table has no holes.

WHERE THE 6 GB GOES (after-fix-pass item 4, item 12): the peak is reached INSIDE THE BOOLEANS; the time is three quarters the row's own checks. At ε 1e-12, wall = build + tessellate + checks, and peak:
| row | wall | build | tess | checks | peak |
| turned ball | 171 s | 55 | 9 | 98 | 0.5 GB |
| ball outside the wall | 461 | 110 | 8 | 334 | 6.5 |
| cone × ball | 548 | 150 | 19 | 360 | 6.3 |
| rod round the pole | 607 | 157 | 10 | 429 | 3.6 |
| ball inside the wall | 849 | 189 | 10 | 640 | 5.3 |
| rod by the pole | 1,482 | 440 | 14 | 1,012 | 3.4 |
| cone × tilted rod | 1,543 | 400 | 8 | 1,128 | 4.1 |
At ε 1e-9: wall 67 to 229 s, build 19 to 46 s, peaks 0.2 to 0.9 GB. So neither reviewer's split is the general one: the build is a quarter of the time and all of the memory. (Taken with a timing print in the row's helper, removed again.) Largest peak 6.5 GB, under 7: the group is max-threads 2. I measured on a 16 GB machine and did NOT read the hosted runner's memory; the site says 16 GB is what the 2 rests on.

FINDING 1 AND WHAT FOLLOWED (all ruled; shipped variant's numbers):
- (a)+(b′): a part halved while its ρ upper bound exceeds twice its lever; the lever the hull's. The "farthest control" refinement is NOT in the tree (its mutant survived; dropped; everything re-measured without it).
- Item 14: tube halving built as ruled. Cone tilted sections probed (14.5): fine.
- Depth 20 as ruled, with the budget (512) and the 2.0 allowance under your conditions.
- 300 seeds at depth 20, 2.4 million asks, none refused, none under: sphere by band 1.214, 1.275, 1.260, 1.265, 1.272, 1.318, 1.381; cylinder 1.306; torus tube 1.497 (bound/true 1.582); cone tilted 1.335. Most restrictions any part took: 47 (sphere/cylinder arcs), 11 (meridians), 15 (cone), 93 (drawn-nets search), 1 (fitted corpus). Nothing near 512.
- Budget condition 1: exhausting it does what the cap does (reads the rest as it stands), no refusal of its own; `a_net_beside_a_torus_core_circle_spends_its_budget_and_is_bounded` is the row (519 restrictions counted, bound sound, azimuth within 1.2). Condition 4: the count has no reader without a seam, so the core-circle row is held by the clock (2 s; 5 ms and 18.7 s), in the fast set at 16 ms.
- WHAT MOVES against e9e285cdbf14: four cells, the turned ball at δ 1e-3 (2830→2826, 2820→2818, 2910→2908, 2740→2736). Depth 6 → 20 and the tube halving move NOTHING on the fitted corpus: 58 bounds bit-identical, 72 cells identical, cost unchanged.

MUTANTS: 21 on a8ea845311 (after it: docs, the budget-spending row, config, tracker; no line of speed.rs's code). 19 caught, 2 SURVIVE, both in the table with reasons:
- "a restricted control that does not certify is boxed" (item 10's second arm): no admitted net reaches it; sentence at the arm.
- "the image's piece breaks not cut at": NEW SURVIVOR. With parts halved to depth 20 no row, no search and no corpus cell reads the cut (the corpus is bit-identical without it). I did NOT remove the cut (the reviewed design; the mint certifies its sector condition on those pieces; every number was taken with it). It is dead weight to delete in a follow-up, or it wants a row I could not find. YOURS TO RULE; I recommend a follow-up deletion with the surveys re-run.
One row deep (said in the table): the review's next-stretch's-levers spelling (item 11) is caught by the nets search ONLY; depth-at-6 by the arc-58 row only; tube-reads-ρ-only by the tube quarter only; no-budget by the clock row only; unbounded-speed by the range's-ends row only.

THE FIRST DELTA REPORT, items 1 to 9:
1. Done. The nets search cuts each image into one to six pieces at drawn non-knot parameters; both forms of the mutant are in the table (first part's restriction: the arc-58 row and two searches; a half reading its parent's / its sibling's: static rows and searches).
2. Done. `.config/nextest.toml` says what was measured (table above); "the time is the booleans'" is gone.
3. Done. The turned-ball doc says each part's lever is read on the net restricted to it.
4. Done. The "60 cells" sentence names its corpus; the moved cells are listed once, with counts.
5. Done. One home: `rate_rows::charts_about`; `speed_rows::projected_charts` and the searches read it.
6. Done. One sentence at each uneven net naming the other.
7. Done as sentences (the two comparisons differ in kind: mine needs each overlap's ends to cut parts, the accel twin keeps a largest bound); the memo is filed, `tesslane/a-nets-speed-table-is-rebuilt-on-every-ask` (P3) with the cost.
8. Done. `ThroughPole`'s doc: the row run on it is a net through the axis; no net clear of the axis was found to read it.
9. Not unified, named: `rate_rows`' `slope` is one chord's slope checked against a box per chord, not a sampler of a largest speed; the PR body lists it as the second exception.
Judgement: `net_stretches` is split (`part_stretches`, `hull_levers`); its doc keeps the overlap paragraph in bold only; `NetUnbounded`'s doc lists its four causes; `true_speed` says it is a second truth. The unproved-lemma paragraph STAYS, naming `a_net_through_the_axis_refuses`: I did not check the reviewer's argument line by line, and the hull lever does not make it unnecessary.

THE SECOND DELTA REPORT, items 10 to 16:
10. First arm: reached, a row (`a_net_at_the_ends_of_the_floats_range_refuses`; its mutant reds). Second arm: not reached by any admitted net; sentence at the arm; listed as surviving.
11. Re-run in the review's spelling: the nets search only; said so. No static row holds it.
12. Done: test group `section-trims`, max-threads 2, `ci` profile; peaks and basis at the site; rows at every ε; the numbers above.
13. On the `sectarms` row: retitled, "unreproduced" out of the title, the 1e-9 / 1e-12 table of both reviewers and mine added. Whether the ×100 report is this was NOT checked and the row says so. One fact against "ε alone": the turned ball does not grow (55 s, 0.4 GB at 1e-12).
14. Above.
15. Done: the overlap paragraph says which statement each form is true of.
16. Done: the tracker row and the PR body state the cure as it is, with the turn family's numbers.

THREE REDS OF MY OWN ON THE WAY, each cured in the head: hosted clippy on 8ca6a0e4cd (cured at e9e285cdbf14); the `bracket-mid-by-hand` gate on c91180539a2c (two midpoints; I had run clippy and not the gates before a hook-forced push); the turn-spread search at a hosted seed on c91180539a2c (the depth). Since then the gates and clippy run before every push.

ONE MORE THING SEEN AND NOT CHASED: a quadratic with subnormal weights (5e-324, 1e-323, 5e-324) refuses `ThroughSingularSet` for a curve half a unit from the axis (its restricted controls round to a box that reaches the axis): sound, a false cause, read on the depth-6 tree and not re-read at 20. In the PR body's "measured and not cured".
