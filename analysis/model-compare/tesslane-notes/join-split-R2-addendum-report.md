PR 7573 ADDENDUM — FINAL (head 56f3ec37d0; base 080fefddfef6)

**Verdict: APPROVE-WITH-FIXES.** My delta MAJOR (the lone ring) is cured; I found nothing new of MAJOR weight. The fixes are wording only (below).

**Rebuilt:** nothing. The container, worktrees and targets survived. I checked out both trees, re-applied my digest instrument and env-gated mutants (trigoff, chartmid, swapwhole, swapuv, wrongrow) and rebuilt. Two whole-suite runs had to be narrowed: main's `quadric_pair_sections` and crossing-rods rows take more than 14 minutes each in a debug build, and so do several of main's newer `sweep` rows (as with the implementer's 5-minute cap).

**R-A: AGREE.** The census on this head differs from c58b8f's only by the `Result`, the typed refusal of a side used more than twice, and `Ok`. The pair-trigger code is byte-identical, and nothing of e8f4d0b640 is left in join.rs, tessellate.rs or lib.rs. I did not re-take the family table (2,048 cells, H1/V2/V3). My own class contains no three-face cell; in it, 0 are refused, non-positive or open on either tree.

**R-B: AGREE, reproduced.** Trigger off → on, my `sweep` subset (11 modules: the six trigger rows' modules plus controls):
- `a_circle_beside_a_pole…`: 392,470 → 636,354 (+243,884). Per face: 31,427 → 94,279 and 31,445 → 49,261.
- `a_trimmed_face_cut_beside_its_pole…`: +169,500.
- slanted bores: +1,224. snowman cut: +228. near-tangency lens: +32.

All match the description. "Already sound": the rows pass their own `check_mesh` and volume reads with the trigger off. I took no volumes myself, so I cannot confirm "for nothing" beyond that. Without spheres_crossing, my subset pays +0.19% (taking out the cap row's trigger-off early stop). The one body with no near-pole density that pays more than 1% is the slanted bores, at +2.9% of its row; it is a pinched, thin body, inside the trigger's own class. The control modules (shell_curved_mouth, degree1_loft_slabs, pole_ball_shells, one_segment_loop and others) move by 0. I would merge on it. NOTE: the unit's condition (c) still reads "about 1%". Restate it as the purpose you ruled on, rather than leave its letter exceeded.

**R-C: HELD.** The description now says the foot is not what recovers the bodies, and that the wider trigger was built and withdrawn on the overhead condition. I found no overstatement left.

**Claims**
1. HELD: see R-A.
2. HELD. Over 183 rows (the split's mesh rows plus `snowman`):
   - Corners swapped whole: 16 red, which is 14 in mesh plus the 2 snowman rows, so it agrees with "14 mesh rows".
   - The uv alone swapped: 0 red. That is what held()'s doc says (the certificate reads corners as a set). Accepted.
   - Another face's row (my form: cert and outward both from the first other curved face): 4 red. every_lane fails `FoldedTriangle` at δ 1e9, and the shell, bored-ball and every-ε rows fail with `FoldedTriangle`. Caught, but I did not reproduce the specific "CertificateExceeded at δ 0.02" path.
   - Chart midpoint: 4 red, including snowman's 68° witness ("got FoldedTriangle").
3. HELD (DEMONSTRATED). My probe, rod cap and wall with a lone-vertex ring:
   - Cap (plane): plain, memo-fresh and twin-then-ringed all refuse `EmptyLoop`, the same as plain. Ringed first then twin gives the twin's fresh bytes.
   - Wall: both orders give the plain door's bytes; the ringed face is its own entry (memo 4 → 7 entries).
   - NOTE: the twin also misses on two other faces (3 misses), so some reuse is lost. Not a defect.
4. HELD.
   - Merges read with `--remerge-diff`. c60dadad: the collapsed-rows pins take main's side, then a2d3b83 re-pins one, and the row passes on head; the funnel row takes main's version. cd36a9bf: planar.rs keeps main's `flip_boundary_slivers` and the branch's `Splits::default()`.
   - My 1,348-cell class, head against base: 1,324 meshed on each, 0 check fails, 0 beyond δ, 0 negative, 0 flat, 0 under half. The torus sliver (24 cells) refuses `UnsupportedCurve` on both trees: main's change, not this unit's (it meshed on 401ff).
   - I did not re-take the bored-ball table or the family's least 0.014.
5. HELD. mesh (crossing rods and quadric_pair excluded), base against head: 13,798 paired calls, 13,619 identical, 19 flips (the bored ball's 14, the ringed tube's 3, the lone ring's), every one base refusing where head meshes, 0 lost. Per-row deltas equal the PR's table: cone +436, rod +560, thin cap +8, ringless +36, funnel +664, quarter-turn −24, walked −436, no-walked −88, split_side −172, k_stream −8, lens −8, collapsed −380, d9 −90. sweep subset: 0 lost, 0 gained, 0 flips. The three bisector_nodes reds (a_rim_near_a_node…, an_edge_near_a_node…, the_near_node_poses…) are boolean `TiedVertexUnread` / `Escalated` failures, red on the base too.
6. HELD. Cap row: 30 cells in 0.5 to 1; the three witnesses moved from exact fits to the same 0.5–1 band (fixing my delta MINOR); the three-face cell asserts closed (via `enclosed`) and ratio > 0, and its doc points at the family row. Shell row: `SHELL_MARGIN` 0.45. The chartmid mutant reds snowman at the 68° witness.
7. HELD. On the base, `degree1_loft_slabs::an_interior_arc_refined_by_its_neighbours_lofts` passes (30.6 s). It meshes all three cases; the `[0,1,0]` loft is not in it and I did not run it alone.
8. HELD. Base at ε 1e-12: `d9_mesh_goldens` (both rows) and `perf1_torus_sizing::torus_sizing_sweep_is_sound_tight_and_on_the_ideal` are red on 080fefddfef6 alone (the latter "pinned to stop on limb 2's kernel limit … and it passed"; the d9 rows a BlendRefusal). Hosted CI on the head: every run job succeeds, including gate ok; the change filter skipped demos, tools, viewer, interval and step export. Head mesh at ε 1e-9 locally: 577/577 (exclusions above).
9. Nothing found. Read by commit: 636ac80 (`Corner` and `Piece`; `point_at`'s range guards; the census's typed refusal), a2d3b83, 12120ea, 90b027c and the merges.

**Findings**
- NOTE (BY-INSPECTION): join.rs `census` refuses a side used more than twice with `TessellateError::Triangulation`, a variant named for CDT failures, for a different cause; it is unreached. unsure.
- NOTE (DEMONSTRATED): R-B's condition text, above.
- NOTE (DEMONSTRATED): a ringed face's twin misses beyond the ringed face itself (memo 3 misses).

**Style, exercised on the delta:** Q1 (one `straight_midpoint`, so my two-spellings NOTE is fixed; one `Corner` type), Q2 (held()'s set-reading doc matches the swapuv result), Q3 (cap row fits became margins), Q4, Q8 (join.rs census and split read whole). **Rubric moved:** test quality 3 → 4 (corner, wrong-row and fold mutants now caught by real bodies; witness fits now margins); doc honesty 3 → 4 (moved list matches the base; R-C stated); idiom 3 → 4 (corners travel whole, one midpoint).

**Executed:** probes for the class (head and base) and the lone ring; instrumented mesh on base and head; sweep subset with the trigger on and off, and on the base; 4 mutants; base ε 1e-12 rows; the loft row on the base; hosted checks. **Read only:** the conflict resolutions, the family table, the census's n > 2 argument.
