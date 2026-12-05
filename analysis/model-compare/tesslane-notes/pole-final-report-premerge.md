TESSLANE near-pole-circle: FINAL REPORT. Branch tesslane/near-pole-circle, head 33ae536093 (pushed). No PR opened. The PR body follows in full in the next message.

STATE
- Route (A) is built and committed on the base 24cb41990c5. No merge is committed yet: PR 8033's head is not up.
- Commits: 07c67b2a88 (the rule), 0728f81877 (one family + reader + rows), ad8720bb93 (cone row + ssiarith filing), f18469e103 (route_rows goldens), 33ae536093 (stage-2 tables in the row file).

THE SEVEN NOTES
1. The rod at gap 1e-6, δ 2e-2, explained. The folded triangle is the pole vertex plus the two arcs' chord points at their closest approach (u = π/2 and 3π/2, 7.7e-4 either side of the pole), where the halving lands exactly on the symmetric approach. The three are collinear in 3-D to 1e-6 across the strip, so the triangle stands on its edge. It is not a long chord beside short ones.
   - Scratch merge with origin/main at 8c59af5f8e (main had moved past 4dfc86c898e). It needed one fix: main's new coincident_end_floors calls tighten, which now returns a Schedule.
   - With the fold point, the rod at gap 1e-6 and 1e-4, δ 2e-2, meshes (121 points), passing volume and outward winding. So do the ringed tube at δ 2e-2 and the tilted pair at d 1e-5, δ 1e-1.
   - Still folding with the fold point: the 1e-7 circle's six cells (beside the pole and on the trimmed face; each union and a∖b).
   - Cure, not cover: the census and the independent outward oracle both pass. The final waits on the real merge.
2. One family. The uniform path is gone. A cut is kept only if it asks strictly fewer chords; a tie stays uncut. An edge no cut helps is the uncut member, one piece per sub-arc, minted t₀ + Δt·i/n, the old expression. With joints, the uncut sub-arcs ask at most the old settled count (each sub-arc's ask ≤ ⌈whole/m⌉). The doc says this and nothing about what does not move. Row: schedule::a_cut_is_kept_one_chord_under_and_a_tie_stays_uncut.
3. Slower cells.
   - The cost was each side's reader being built twice: once for the whole-span bound, once for the pieces. speeds() now builds it once.
   - PIECE_SLACK 9/8: a piece within 9/8 of its floor is a leaf (bounded loss, stated). The plateau property still holds, since the floor is a true lower bound.
   - Rod gap 1e-2 / −0.05, same machine, back to back: base median 0.108 s, head 0.150 s (+0.04 s a mesh, range 0.088–0.26 against 0.078–0.19). For that, 149 → 104 chords at δ 2e-4. Owed if you want it smaller.
   - All spline_section_trims rows are already in the slow set, so no fast-set bar moves.
4. MAX_PIECE_ASKS' doc now says what it rests on (a choice of work: 2¹¹ cuts; asks are spent only above 9/8 of the floor). The 1,615 is in the PR body.
5. ChordBudget's readers:
   - the Python note through name() ("chord_budget"); no stub or test names it;
   - tracker rows the-sphere-trim-shape-refusal… and a-needle-cone…, both updated;
   - the closed sphere-face-bounded… row and DUAL-REVIEW-LOG, history, left;
   - the demos' "chord budget" means δ, which is unrelated.
6. FoldedTriangle, pinned as what they are. On the base / on the main merge:
   - 1e-7 beside the pole ×3: fold / fold
   - 1e-7 trimmed face ×3: fold / fold
   - tilted d 1e-5, δ 1e-1: fold / meshes
   - ringed tube δ 2e-2 ×2: fold / meshes
   - rod gap 1e-4, δ 2e-2 ×2: fold / meshes
   - rod gap 1e-6, δ 2e-2 ×2: fold (new; uniform drew it) / meshes
   The sweep want tables pin the 1e-7 ×3 + ×3. The tube's row is unchanged, and the rod's spline_section_trims rows are slow-set and unchanged on this base.
7. geom-brep curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red: red on 24cb41990c5 alone, same release profile and default ε, the same message. It is the base's, not this branch's. Not fixed.

CONDITIONS 2–13, briefly
- (2) Side order, bit for bit: the_schedule_is_the_same_whichever_side_asks_first.
- (3) Never finer: by construction; the arms row asserts n ≤ the uniform count on the corpus bodies.
- (4) Yardstick: +92 to +96 a decade of d, against the argued bound of 159.
- (6) Phase:
  - synthetic, 512 phases: 357–365;
  - the real pose, 16 spins of the second ball: within a tenth, except where a seam vertex lands on the approach, which halves the count. Both mechanisms are pinned.
- (5) Crease joints: the flat-sides row catches a one-ulp joint mutant. The corpus (loft, elbow, tube) has no rim of several sub-arcs, so no corpus row can.
- (8) Work bound: reached in a row.
- (11) Cone apex row, flat in d to 1e-5. At 1e-6 the boolean trips march_cone_ruled's coverage debug-assert: filed as work/ssiarith/a-ball-beside-a-cone-apex-misses-a-march-component.md. Spindle: no boolean builds a ball by a lemon's apex (CurvedPairUnsupported), so it is unreached. Ring torus and spline arm get what the rule gives.
- Mutants, all caught: tie-cuts, never-cut, whole-bound-every-piece, budget off by one, joint one ulp off.
- (13) What moves:
  - tilted_sphere_pair's near-pole row; spheres_crossing's two want tables;
  - mesh route_rows: the four x0 0.3 digests and two K-stream rows (185 → 165 vertices);
  - memo digests;
  - renders: not rendered, a [render] commit is owed;
  - PR 7573's trigger cost: to re-take after the merge.
- Suites: mesh all pass (release, slow set included). sweep's 72 meshing files: 683 of 688 pass, and the 5 that fail, fail identically on the base. Clippy -D warnings is clean for mesh, geom-brep and mesh --features budget.

NEXT, when PR 8033's head is up: merge it, fix coincident_end_floors' call as in the scratch merge, re-take the folds and nets, re-take PR 7573's pair-trigger cost, then render.
