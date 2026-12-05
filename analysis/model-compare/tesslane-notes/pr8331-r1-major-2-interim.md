REVIEWER lane, PR 8331 @ c02b6b71e7 — MAJOR 2 (DEMONSTRATED) + interim report (past ~60 min; review continues).

**MAJOR 2 — two of the unit's own new rows are red on the frozen head's hosted CI, at ε 1e-6 and 1e-12.** Run 47541256389 (head SHA c02b6b71e7, checked), job `test (app)` (145740546863), step "test (eps 1e-6, 1e-12 — the eps-sensitive crates and test files this diff touches)"; `gate ok` red with it.
```
FAIL [eps 1e-6]  mesh chords::tests::near_a_pole_the_count_grows_as_the_log_of_the_distance
  panicked at crates/mesh/src/chords.rs:1465:14: the pair unions: Escalated { decision: Coincidence(VertexOnCurvedFace, Moot), diag: Indeterminate { margin: … -1.400000000095769e-6 …, band: Band { zero: 1e-6, escalate: 9.99e-6 }, predicate: Some("bool_vertex_face_side") } }
FAIL [eps 1e-12] mesh chords::tests::near_a_pole_the_count_grows_as_the_log_of_the_distance
FAIL [eps 1e-12] mesh chords::tests::the_schedule_is_the_same_whichever_side_asks_first
  panicked at crates/mesh/src/chords.rs:1465:14: the pair unions: ResultInvalid { findings: NotFinished { findings: [Pcurve { … Escalated { check: AzimuthPeriod, … margin 1.2496670365180762e-12 …, band zero: 1e-12 …
```
Both die in `spun_pair`'s `.expect("the pair unions")`: the fixture's boolean does not build at those ε (d = 1e-6 is inside the 1e-6 band; the d = 1e-4 pair meets the lathe row's `AzimuthPeriod` at 1e-12 — `sweep`'s `tilted_sphere_pair` already says "Pinned red at ε 1e-12" for the same body). Neither row stands down by ε, and neither is in the slow set, so the gate runs them at all three ε. The PR body's "`mesh` all pass (release, slow set included…)" is true at ε 1e-9 only and does not say so. (The two rows that ARE ε-gated by being slow, the spin row and the cone row, build the same fixture: unchecked at 1e-6/1e-12 by me yet.)

The other red, base's not the unit's (checked on the base's own run, not taken from anyone's list): job `test (kernel)`, same step, `FAIL [eps 1e-12] sweep::all self_intersection_proves_injectivity::a_flush_union_at_the_session_boxs_wall_holds` — identical FAIL line in run 47525812360 on 06c254b763 (job 145692390546). Everything else on the head run is success/skipped except `scene inputs + uv sheet + wild montage`, still in progress when read.

**Interim verdict: NOT-MERGEABLE-AS-IS** (MAJOR 1: the work bound exhausts on the unit's pose and its three claims are false; MAJOR 2: own rows red on the gate).

MAJOR 1 addendum: the cell I left running ended — `tilted d=1e-4 δ=1e-5: Ok verts 5243438 tris 10486872 check true 794.236s` (3.6 M chords on the one edge), against 4.2 s for the same balls at d = 1e-1 and 9,332 chords / 0.10 s of search with the cap lifted. On the base's rule that cell is an instant `ChordBudget`.

So far, other claims (head, release, ε 1e-9; my own probe: 24-point dense sample of `image.eval` per chord, cross-checked against `surface.eval(uv)` vs the carrier's 3-D point, ≤ 7e-11):
- 1 premise per chord: HELD in 460 (body, δ) cells — tilted pairs d 1e-1…1e-6 (+16 spins at 1e-3 and 1e-5), circle beside a pole 1e-1…1e-7 × 6 ops, r 1e-3 ball, rod by/round the pole gap 1e-2…1e-6 and −0.05 × 3 ops, cone ∪/∖/∩ ball d 1e-2…1e-5, donut × rod/ball, loft, elbow, lantern, lentil, waisted, dome, spool, turned ball × cylinder; δ 1e-1…2e-4 (1e-4 on the pairs). Worst chord 1.000000 of a step, no chord past 1 + 1e-9.
- 2 never finer than uniform: FALSIFIED by one chord — `Schedule::of`'s `share = (b − a)·n/span` is not `n` in f64 on the whole span, and `share.ceil()` then gives n + 1 (8 edges in my bodies, e.g. rod gap 1e-4: n = 23 where the carrier's own count is 22 and the side asks 20). Python on the expression: ceil(x·n/x) ≠ n for ~5 % of (x, n). MINOR, details in the final.
- 7/8: folds found that the PR's "What still refuses … is the whole list" does not list (circle beside a pole 1e-5 folds at δ 1e-3 between δ 1e-2 and 2e-4 that mesh; 1e-3 folds at δ 1e-1; rod gap 1e-6 folds at δ 1e-1). Base differential running to say which are the unit's.
- 11 retirement: one live reader left, `crates/geom-brep/src/pcurve_cache/speed.rs` `HALVING_DEPTH`'s doc still argues from `trimmed::MAX_SPHERE_EDGE_CHORDS` / `SphereTrimShape { ChordBudget }` ("the mesh refuses its edge by count before this depth is what limits the bound") — the premise is gone, not only the names.
- 4: no body of mine has a lattice-reading rim of several sub-arcs either (max joints 1 everywhere).
Pending: base differential (counts, folds, suites), mutants, order/reversal, ε 1e-6/1e-12 of my probe, timing, the filed cone row, README clause, style lane.
