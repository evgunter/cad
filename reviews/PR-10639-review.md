# Review of PR 10639 at 7c556afd5d

**Verdict: APPROVE-WITH-FIXES.** One MAJOR to fix before merge (`Interval`). I found no wrong body in about 100k cuts.

My rows are on **`lever/split-face-review-10639`** (73c2d55e73), not `lever/split-face-review`: that name already holds the review probes of PR 10108, and I left it alone. Three of the four tests are red on the head. I compared against 60511be65d, the merge base; the body used ac2a95da0.

## Findings

**1. MAJOR. At `Interval`, a cut square to a bore's wall refuses; the base lands it.** `crates/topo/src/splitting/knife_edge.rs:190`, `Cut::leaves_a_knife_along`. DEMONSTRATED: red row, base/head differential.
- Body: a 4×4×1 plate with a bore of r = 0.5, cut by the plane through the bore's axis and a rim vertex. This is the plainest section of a bored plate.
- The head refuses under `split_knife_edge_side` with the margin enclosed in [−1.41421356, 1.41421356] (√2 is the face's reach), at ε 1e-6, 1e-9 and 1e-12. `f64` lands.
- Of 106 `Interval` poses at 1e-9 the base lands 22 and the head 16. All 6 lost are this pose: azimuths 0, 0.3 and 1.1, both normals. Azimuth π/2 refuses on both. Leans of 0.3 and 1.0 rad land on the head.
- Cause: `turned_toward` of a cosine that encloses zero returns the hull of both directions, and `facing` is then asked for its sign. At a right angle both sides are corners, so no answer there can matter.
- Row: `a_cut_square_to_a_bores_wall_lands_at_interval`, with a green `f64` twin.

**2. MINOR. A cut that leaves no edge on a long bore is called a knife edge.** `knife_edge.rs:180`. DEMONSTRATED: red row, differential.
- Body: a washer of bore radius 0.01, outer radius 0.03, length 1, cut through a rim point by the tangent plane leant 1e-8 rad along the axis. The plane stands 10ε off the wall at the far rim. The base lands both normals (0.000825 and 0.001688, sum right, tier 3 passes). The head says `KnifeEdge`.
- On the PR's own 1 mm × 0.1 washer, leans of 0.3 to 0.9 ε/r stand 30ε to 90ε off at the far rim and also say `KnifeEdge` ("tangent to a curved face where it cuts"). The base refuses those too, as in band under `enters_material`. The PR's row `a_plane_leaning_off_a_bores_wall_leaves_no_edge_on_it` starts at 5ε/r, just past the fault.
- Also a needle cone (half-angle 0.05, rim radius 0.025, 1 rad sector) leant 4e-8: the base lands both normals (0.499669 and 0.000029), the head says `KnifeEdge`.
- At ε 1e-6, four ordinary washers and counterbores leant 10ε to 20ε along the axis land on the base and refuse in band (`dihedral_wedge`) here.
- Cause: the reading "from above" folds its lever with the wall's radius, so a tilt along the ruling is measured over R and not over the length. Tangency is asked before the check that both bounds are off on one side.
- MINOR because it only ever refuses, and what it loses that landed is a narrow window.
- Row: `a_plane_off_a_long_bores_far_end_leaves_no_edge_on_its_wall`.

**3. MINOR. A narrow concave wall refuses cuts whose halves pass tier 3.** `knife_edge.rs:207`, `split_knife_edge_straddle`. DEMONSTRATED: red row, differential.
- Body: a bar 1 long with a cove of r = 0.05 and 0.01 rad (a wall 5e-4 wide), cut 1e-6 rad off the wall. The base gives 0.0799 and 0.0001, matching the exact section area, and both halves pass tier 3. The head refuses: 5e-10 from below, 5e-8 from above.
- 57 landed cuts are lost in my grids: 38 of 45,156 prism cuts, and 19 of 480 narrow coves (the base lands 85).
- All are on one normal. On the other, the base failed at the join.
- Cause: from above, the lever is the reach along the edge; from below, it is the run across the wall. Tier 3 counts the run along the edge.
- "Over the face's own run" arguably licenses the refusal. "The reading that tier 3 makes of an edge" does not. One of the two sentences needs to give way.
- Row: `a_cut_along_a_narrow_coves_edge_lands`.

**4. MINOR. The body's headline is false beyond its grids.** "No cut that lands on the base refuses here, in anything run" holds only for its own grids; findings 1 to 3 are counterexamples. DEMONSTRATED.

**5. MINOR. Nine decisions have no row I found that goes red.** DEMONSTRATED by mutants, with a limit. Each mutant ran at 1e-9 over the `splitting`/`face_reach` rows of `topo`, 44 related `sweep` rows, and about 4,400 probe cuts (vertices, cones, prisms). I did not run the body's 1281 rows, so one of those may catch some. All nine changed nothing:
- the early exit for bounds on one side, widened to (On, On);
- only the first ruling read at an apex;
- no known point read as "no knife" and not `KnifeEdgeUnread`;
- `extends_to` for (On, On), forced false and forced true;
- `neighbours_side` checks only the first face beside the entry;
- the knife reads the classes after rule (a) moved them;
- the apex's crossing point taken at 0.02 and not 0.5;
- every boundary piece counted as meeting the ruling plane;
- an unresolved divider treated as riding. The body reports a row for a close relative of this one.

Four others went red: material side not asked, `FaceAcrossItsEdge` dropped, known point across ignored, in-plane in band accepted.

**6. NOTE. `KnifeEdgeUnread` was reached by no cut** (0 of about 100k). It is a public arm with a user-facing message, and the body does not list it with the refusals that no body reaches.

**7. NOTE. `vertex_section.rs` still reads the tangent plane at the vertex** (`VERTEX_SECTION_SINE`) for a face the section enters. It refuses or divides, and takes no side. BY-INSPECTION.

## Claims

1. **Held**, by reading `rules`, `neighborhood`, `finish`, `join` and `parallel_face`. See finding 7. The `finish` and `join` changes are documentation only.
2. **Broken**, by findings 2 and 3 (refused though no edge is left, or though tier 3 passes the halves). I found no cut called a corner that tier 3 reads as a cusp.
3. **Held.** Pits opening both ways, plugs and coves behave. Sphere, torus and spline sectors refuse as `CurvedBooleanUnsupported` before the reading, so for those kinds this rests on inspection.
4. **Held, not shown.** I found no body that tells "on the wedge's side" from either side, so the body's surviving mutant still survives.
5. **Held.** No wrong half in 45,156 prism cuts against an exact area oracle, 39,105 cone cuts, 1,956 near-vertex cuts and 16,800 random slanted cuts (5,600 at each ε), with both normals and a which-side check on vertices and edges. At 1e-12 my volume oracle did not resolve 29 cuts, the same 29 on the base; those are unchecked.
6. **Held**, by argument. Above/On/Below arises at ordinary crossings through an edge, where both sides give the same bodies.
7. **Held at `f64`**, though "every ruling" has no row that I found (finding 5). **Not tested at `Interval`**: apex poses refuse `sector_apex_window` on both sides.
8. **Broken**: findings 1 to 3. Booleans that split were not tested.
9. **Partly broken.** `KnifeEdge` says "unbuilt" in both `reduce` and `finish`, but in finding 2 its "tangent where it cuts" is untrue. The other refusals I read say what they tested.
10. **Held for code**: nothing live uses the removed names. Prose still cites them; see Style.
11. **Held**, by reading. The new `f64` uses order or select, and hold no rounding bound. Answers at `Interval` are enclosures, finding 1's margin included.
12. **Held**, by argument. I took `m5_pr9_sector2`, the long cylinder, the short ruling and the `EdgeEndsAcross` rows from the geometry. `refusal_concision_chains` changes wording only.
13. **Partly held**: finding 5.
14. **Partly checked.** At 1e-9 the kinds of move match the body's: join failure to `EdgeEndsAcross`, coplanar in band to landed, knife edge to in band. I did not repeat its counts, its 20 mutants, the demos or the slow sets.

## Deviations from the specification

- Reported by the body: the second proof of `AllOnSideOrZero`, the mixed neighbours, two unreached refusals, the surviving mutant.
- Not reported:
  - the lever folded with the wall's radius (finding 2), where the specification says "the face's own run";
  - the refusal where the run along the edge and the run across it disagree (finding 3);
  - `KnifeEdgeUnread` reached by no body.

## Scope and ergonomics

- The scope is right. Many failures at the join are now refusals at the vertex that name a face. In the random slanted cuts at 1e-9, nothing that landed was lost and 35 cuts newly land.
- `EdgeEndsAcross` is common: 623 of 5,600 random cuts, some at 0.05 to 1 rad. In that set each one had refused on the base too.
- "Move the split plane off the tangency" is good advice for a real tangency. In finding 2 the plane is already off it.

## Rubric

- **Idiom and structure: 4.** Typed readings and one place for each act; the order of checks in `leaves_a_knife_along` carries meaning that only prose states.
- **Test quality: 4.** Rows assert volumes and tier 3 and say what turns them red; no `Interval` row covered finding 1's plain cut, and see finding 5.
- **Doc and comment honesty: 3.** Candid about its survivor and gaps, but "over the farthest the face stands" is not what is computed, and the headline claim is too wide.

## Style

Questions exercised: Q1 to Q8. The first two matter most.

- `knife_edge.rs:44`, Q5, sure. The doc says a tangency is read "over the farthest the face stands from the vertex". The lever is folded with the wall's radius, so on a bore of r = 0.01 and length 1 it is 0.01. The doc promises the reading that would avoid finding 2.
- `crates/topo/README.md`, `[topo.split-face]`, Q4, likely. "The reading that tier 3 makes of an edge" and "over the face's own run from the vertex" disagree on a narrow wall, where tier 3 also counts the run along the edge. The page states both as one rule.
- `knife_edge.rs:1-51`, Q2, likely. The module doc is about as long as the code it governs and argues the order of the checks. That tangency must come before the same-side exit (`:180`, `:185`) is held only by this prose.
- `crates/sweep/tests/split_tangent_edge_curved.rs:173`, Q4, sure. It still says "a knife edge the split, having no declaration channel, cannot make". This PR retired that reason; the refusal is now "unbuilt".
- `work/tang/a-material-crescent-tangent-line-builds-two-coincident-cusp-edges.md:111`, Q4, sure. It quotes, with its file, `mod.rs` text that this PR deleted. The row already calls that reason out of date, but the citation now finds nothing. Same class as the item above.
- `work/cleavetail/split-shoulder-refuses-one-orientation-at-the-reduction.md:37`, Q4, sure. An open row explains itself by `tangent_sector_osculation`, which no code has now. `docs/K-REPORT.md:1744` lists it too, as history.
- `crates/topo/src/face_reach.rs:187` and `:220`, Q7, likely. `f64::MAX` goes through a scalar `min` as "nothing found" and is compared afterwards. An `Option` would say it in the type.
- `Reach::known_runs_from_line` and `crates/topo/src/wedge_reach.rs:280` (`run_from_edge`), Q1, unsure. Two readers of a face's run from a line, differing in whether the run along the line counts. That difference is behind finding 3.
- `knife_edge.rs:144`, `rules.rs:396`, Q2, sure. Comments wrapped mid-sentence at half width; in `rules.rs` a detached `claim?;` follows one, so the reader needs the comment to see why the claim is bound first.
- `rules.rs:375`, `knife_edge.rs:98`, Q7, unsure. Pairs of arguments packed in tuples, `(star, k)` and `(faces, read)`, with no name for the pair.
- `KnifeEdgeUnread`, `InPlaneFacesDisagree`, Q3, likely. No body reaches the first; the second is reached only at a coarse band. Their messages have not been seen from a cut at the working ε.
- PR body, "What it moves", Q6, sure. The grids "were scans and are not kept", so the headline differential has nothing that goes red if it stops holding.
- Q8: nothing to report.

## Rows I would keep

All three files: the `Interval` cut and its twin as they stand, and the long bore. Keep the narrow cove only if finding 3 is ruled a fault; otherwise it should assert the refusal. The long bore and the cove run at 1e-9 alone and return early at other ε. I saw the base land these poses in probe programs, not by running the rows there.
