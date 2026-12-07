PR 8331, final report for both files: frozen head fba5d877d5, hosted gate ok green (closure still running at send).

COMMITS this round: e799409859 (items 1, 2, 4, 5), 6a661f5a08 (items 6, 8), 822724d8d0 (item 3), fba5d877d5 (merge of main: chords.rs conflict on main's sub_arc_joint → Share; this branch's loop kept and .get() added at its 4 call sites). The join fix is the earlier report, unchanged.

ARM CENSUS (landing logged at every call; final rule; release; slow set in):
- 144-cell grid, ε 1e-12: 144/144 Ok, check true, open 0.
- mesh whole: ε 1e-9 623/623, 1e-6 623/623, 1e-12 622/623 (perf1_torus_sizing, red on main alone).
- sweep's 66 meshing modules: ε 1e-9 656/659, 1e-6 655/659, 1e-12 651/659. Every red is a boolean refusal before meshing (TiedVertexUnread, Escalated, Uncertified, operand order), the same set as before this pass.
- Some(apex): only the four rod:1e-2:a-b cells at ε 1e-12, in the grid and in mesh. stray 0, two-apex 0, everywhere.
- No cell that meshed on 45808492b7 refuses now.
- The pierce body (filed chord-point row) takes no arm and meshes.

ITEM 1, DONE. Each sub-arc root's carrier share is now n/m (own / joints), not (b − a)·n/span. Reproduced first: (0, 2π), 26, 2 counted 28; now 26.
- Rows: that cell, plus an enumeration over 4 spans × n 1..300 × m 2..6 asserting a jointed edge with no side totals exactly m·⌈n/m⌉.
- README [mesh.sizing] sentence now reads "never more chords in all than its roots at one count each: the whole edge, or each sub-arc between its crease joints, whose carrier share is n/m of the edge's n". This PR's own sentence (git log -S: 54d67f92c9).

ITEM 2, PARTLY: the row with a real image could not be written.
- schedule.rs doc corrected: a half whose count does not read takes half its piece's; a root that does not read is a leaf.
- New row schedule::tests::a_half_whose_count_does_not_read_takes_half_its_pieces: a root of 8, ∞ on its right half, 3 on its left → pieces (0,½,3), (½,1,4), total 7.
- The Side::over row with a real image is NOT written. The chart's door refuses every image through the pole: a spline quarter and a circle through it both fail chart_pcurve with NoGeneralLane{Pose, Azimuth}. So no door-made image reads on one piece and refuses on another through the singular set, and a row would need a hand-built image. Your call whether that is wanted.

ITEM 3, DONE. The rename now applies only to UnresolvedWinding on this face; every other refusal is returned as itself, and FoldedTriangle passes through as itself.
- Census of what reaches the arm: in mesh at all three ε and in sweep at 1e-6 and 1e-12, nothing. In sweep at 1e-9, 15 refusals: 12 UnresolvedWinding, each on the curing face itself (after 28–31 fold rounds), and 3 FoldedTriangle.
- So no other kind reaches the arm today, and the narrowing changes no outcome.

ITEM 4.
- (a) the_carriers_share_is_its_own_count now calls production (item 1's rows).
- (b) the spin row asserts premise_holds(&body, 1e-2) > 0 at every spin, documented.
- (c) Sweep of every row this PR added or edited, for "asserts on its own computation" and "count with no premise". 9 hits:
  - FIXED, 3 chords rows: at_a_fine_delta… now reads premise_holds at δ 1e-4; near_a_pole_the_count_grows… and near_a_cones_apex… now assert premise_holds(…) > 0 (they had discarded its count).
  - FIXED, 3 schedule rows: a new helper keeps() asserts every piece's count ≥ its floor (the profile's exact chart displacement, which the half-cap cannot break). Called in a_plateau…, the_approachs_phase… (every one of 512 phases) and an_exhausted_search….
  - NOT FIXED: a_half_asks_no_more… and a_later_sub_arc… use closures not reusable for the check; the exact-pin rows beside them cover piece assignment.
  - ACCEPTED: route_rows a_section_tilted… and the K-stream pins (re-pinned coarser). tessellate's Ok carries each face's certificate within δ, so the pins sit on a δ-checked mesh.
  - BLIND SPOT: a naive brace counter mapped changed lines to rows. Rows whose behaviour this PR moved without editing them (fold-budget rows, older byte pins) were not swept. Helper asserts outside the listed files were taken on their docs.

ITEM 5, DONE.
- carrier_count lifted out of compute_chords: the production carrier count, one home.
- One test helper, sides_on, replaces the three rule_sides assemblies (busiest, the side-order row, the fine-δ row, plus arms_on's hand-computed line and circle count).
- busiest and the fine-δ row now read schedules at the carrier's own count. Their pinned numbers are unchanged: 2,804 chords at 3,471 asks for d 1e-5; 3,330 at 4,095 for d 1e-6, the finished search 3,330 at 4,141.
- arms_on (premise sampled, every side) and premise_holds (premise only, chart-row sides) keep separate jobs; not merged.

ITEM 6.
- (a) MAX_PIECE_ASKS names no reacher.
- (b), (d) schedule.rs's module doc cut from 53 lines to 26, invariants only; the unguarded lattice sentence is deleted. The argument text is in the PR paragraphs below.
- (c) MAX_FOLD_ROUNDS's measurement lives in the README alone; the code doc cites it.
- (e) left as it is: sweep::test_support has no tilted-pair door, sweep's own tilted_sphere_pair builds the pose inline, and adding a public door to another crate for about ten lines is not worth one home.

ITEM 7, MEASURED. Release, the reviewer's probe bodies, per-edge asks and search time; loaded box, so read the times as shares of the meshing call.
- cone:1e-2:aub, meshing time 0.197 / 0.287 / 0.353 s at δ 2e-2 / 2e-3 / 2e-4: the search is 80 / 118 / 167 ms, 40–47% of it, over 55 / 149 / 459 asks (about 0.4–1.5 ms an ask). Two section edges search and gain: 60→21 and 97→28 chords at δ 2e-2. Searches that gain nothing: 0–5 asks.
- rod:3e-2:a-b, 0.107 / 0.129 / 0.152 s: search 18 / 36 / 35 ms over 17 / 35 / 59 asks. Two edges of whole-span count 6 spend 5–7 asks for no gain at 2e-2 and 2e-3.
- thru:0.1 and tilt:1:1e-2 (no spline sections): search 1–13 ms over 121–1301 asks.
- Verdict: no root that is already tight is searched (a count above its floor's ceiling cannot be known tight without asking), so there is no early exit that cannot change a count. The cost is the speed bound's own evaluation on spline-section images. Please file it.

ITEM 8, DONE.
- Yardstick re-taken on this head: busiest edge at δ 1e-2 holds 144 / 212 / 276 / 344 / 412 for d 1e-2…1e-6, +64 to +68 a decade. Fixed in both tracker files.
- The 1e-7 circle re-taken over δ 2e-1…2e-4, ε 1e-9: it folds at 5e-2, 3e-2, 2e-2, 5e-3, 2e-3, 5e-4 and meshes at 2e-1, 1e-1, 7e-2, 1e-2, 1e-3, 2e-4, under a∪b, b∪a and a∖b alike: 18 of 36 cells.
- Not re-taken: the uniform→graded table (labelled PR 8033's head) and the suite-wide totals line (144,226 edges, 213,838 asks, 21.3M chords; as of ef8ec2442a's merge).

PINNED COUNTS THAT MOVED: none, besides the rows deliberately rewritten above.

PR BODY TEXT (adds to the join paragraphs I sent; replace in place):
- "Measured (release)": the yardstick sentence becomes: **The yardstick** (`near_a_pole_the_count_grows_as_the_log_of_the_distance`): on this head the busiest edge at δ 1e-2 holds 144, 212, 276, 344, 412 chords at d 1e-2…1e-6, +64 to +68 a decade, against the argued bound of 159. Uniform multiplies by ten a decade.
- "On this head": the tilted pair at δ 1e-4 bullet stands (re-taken: 2,804 / 3,471 asks; 3,330 at cap, finished at 4,141). Replace "The circle beside the pole, 72 cells: 63 mesh and 9 fold (1e-7 at δ 5e-2, 2e-2, 5e-3)" with: "The circle 1e-7 beside the pole, over δ 2e-1…2e-4 under a∪b, b∪a and a∖b: it folds at δ 5e-2, 3e-2, 2e-2, 5e-3, 2e-3, 5e-4 (18 of 36 cells) and meshes at the other six; the row's grid pins nine of them." Mark the totals bullet "(as of ef8ec2442a's merge, not re-taken)".
- "What still refuses", first bullet: "FoldedTriangle: the circle 1e-7 from the pole at δ 5e-2, 3e-2, 2e-2, 5e-3, 2e-3, 5e-4 under each union and a∖b (pinned on the row's grid at 5e-2, 2e-2, 5e-3), and the trimmed face's at δ 5e-3."
- New, "The cost on bodies with no edge near a pole": item 7's figures. The reviewer's base→head: cone and ball d 1e-2 0.14→0.22 s (δ 2e-2), 0.14→0.28 (2e-3), 0.18→0.36 (2e-4); rod far from the pole 0.106→0.172 s. Here the search is 40–47% of the cone's meshing call over at most 459 asks, so the cost is the spline-section speed bound per ask (filed by the orchestrator), not a search that should have stopped.
- New, "The schedule's argument" (moved out of schedule.rs): a plateau does not stop the search, since a piece is cut whenever the halves' best partitions, not the halves, ask less. The floor is additive the right way, so it reads every depth alike. The greatest-count-first order on one frontier means the budget runs out on the smallest pieces, never on one side or one sub-arc first. Nothing in the schedule bounds an edge's chords; sizing::MAX_COUNT caps the total.
- "Rows": add item 1's enumeration, item 2's ∞-half row, keeps() in three schedule rows, and premise reads in four chords rows.
- "Suites": the census numbers above; hosted gate ok on fba5d877d5.
