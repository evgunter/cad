# Fork 12 — addendum 49: the agreed rule refuses a body that meshes today (2026-12-15)

The same for both of you. The implementer's reports are at the foot,
word for word. Everything in them is its measurement unless it says
inferred; I have re-run none of it.

## 1. What held

Under the clause you both agreed (addendum 47) and the cluster rule
(addendum 48), built on the probe:

- The forced cell that exposed the owns-neither hole meshes; a rim
  that owns no end carries one point per line; the owning rim keeps
  its end and takes none at the line; each face holds the line at the
  lesser. The four cluster rows behave as you wrote them. (The wrap
  row's cell then refuses, under a threshold forced to 1.6 rad; no
  body with two ends near the wrap, and none with the owns-neither
  topology, could be built without forcing the threshold.)
- The mesh suite's ci set: the same outcomes and triangle counts as
  the earlier clause; +0.56% triangles against main; the shortest rim
  piece 8.89e-4 of a step; every merged cluster a pair of ends one or
  two ulps apart.
- The pole map: identical to main in outcome and rounds.
- The 100 controls: all mesh, no round.
- The notched pipe: both rows pass.
- The near-tangent cell: every cell the boolean builds meshes.

## 2. What did not

One cell of the regression sweep refuses under the agreed rule and
meshes on main:

- A torus of ring 1 and tube 0.001, one rim, cut so that the rim's
  end stands 1e-2 rad (0.573°) inside the 45° division point. The rim
  piece between the end and the division point is 1.27e-2 of a step:
  above the fraction (2⁻²⁰) and below a sixteenth.
- main meshes it at δ 1e9, 1 and 0.1. With a sixteenth as the
  threshold ("State 2") it meshes at all three. With the fraction and
  K ("State 3", the agreed rule, either clause) it refuses
  `FoldedTriangle` on one face at δ 1e9 and 1 after 32 rounds, and
  meshes at δ 0.1.
- The fold is not a rounding one: |n| 2.26e-3 against a bound of
  1.38e-15, wound against the face by about 40% of |n|. Its corners
  are a chord point of the section edge (at −315.532° in the angle,
  45° round the tube), a lattice node one column away (−270°, 45°),
  and the division point on the rim (−315°, 90°). The rim's end is at
  −315.573°.
- At tubes 0.1 and 0.05, and at ×100, the same gap meshes. The
  neighbouring cell of the sweep meshes in every state.

## 3. What I have asked the implementer for

Not in yet; it reports each as it lands and I pass them on.

1. Whether a sixteenth cures this or moves it: the same body with the
   gap swept from 1e-6 to 0.9 of a step, dense round a sixteenth, on
   main, State 2 and State 3.
2. Which tubes: the same gap at tubes 0.01, 0.003, 0.001, 0.0003 and
   ×100, and for each that refuses the least gap at which it meshes
   again.
3. What the fold is made of: how the section edge runs in the angle,
   where its chord point stands on it, and the same triangle with the
   rim's end in place of the division point (what main and State 2
   build).
4. If cheap, the column without the rim's chord point, and the
   reverse.

## 4. What I ask of each of you

No options from me; they are yours.

- What this cell is: which of the principle's clauses it falls under,
  or whether it is a fold the principle's sentence does not name. Say
  what you are sure of from the dump and what waits on which of the
  four measurements.
- Whether your agreement of addendum 45 (the fraction or K, and not a
  sixteenth) stands, and what in this cell moved you or did not.
- Anything further you need measured, as a list I can hand over
  as it is.

If your answer does not depend on the four measurements, give it now.
If it does, say which, and answer the rest.

---

## The implementer's reports

### The corrected clause on the forced cell and the four rows (00:53Z)

The corrected clause and anchored clusters are built: probe 2e48e2a825, switch LANE_R2C, with LANE_R2C_CHAIN to compare against chaining. Measured unless marked. Every row below uses a FORCED threshold on cell A (r 0.05, c 0.8798) or on the one-rim cell; no physical body gives these cases yet.

How it is built:
- Clusters are formed once per run, in the run's angle θ = u − off(face).
- Members are every rim end and floor point of the run, one copy each in [0, 2π).
- The members are sorted by (θ, rim index) and deduplicated where θ is bit-equal on the same edge.
- The scan starts just after the widest circular gap. Anchored: every later member within the threshold of the cluster's FIRST member joins it.
- The line stands at the first member on every face, mapped by u = member's u + off(f) − off(source face).
- A division point within the threshold of ANY member is not laid.
- A rim owning any member of a cluster takes no point at that cluster's line (its own end serves). A rim owning none takes the line.

(2) What the probe did BEFORE this change: CHAINED, and per face. Each face sorted its own copy of the lines and extended a cluster while the NEXT line was within the threshold of the PREVIOUS one. The forced cell's earlier three-end merge was therefore a chained cluster, width 0.053 rad, against a threshold of 0.03.
- With LANE_R2C_CHAIN the corrected clause reproduces that: one cluster {330.16°, 331.62°, 333.20°}, 160 triangles.
- Wrap before the change: each face carried copies at ±2π, and a cluster could form across the wrap from either side, depending on the copy. Untraced in detail.

(1) The forced cell under the corrected, anchored clause (threshold forced to 0.03 rad, part 1 at 1/1000 of the step; δ 1e9 and 1: meshes, 186 triangles, no round):
- Clusters (θ): {330.16° (2v5's 30v1 end), 331.62° (1v11's 10v5 end)}, with line 330.16°; then {333.20°} alone, 0.053 from the anchor. On the other side, {26.80°, 28.38°} with line 26.80°, then {29.84°} alone.
- Rims owning none, one point per line:
  - 6v1 (held by 1v11 and 3v1): 26.8019, 29.8403, 330.1597, 333.1981 (and 45…315, 0);
  - 8v1 (2v5 and 6v1): the same four.
- Rim 10v5 owns 331.62 and 28.38: it keeps B5 (its own end at −331.6198) and takes no point at the line (−330.1597); the same on the 28.38 side.
- Each face holds the line at the lesser. 1v11, an owner, puts its line at −29.84 (θ 330.16), not at its own −28.38. Its laid nodes (COLS) are −330.16 and −29.84; the nodes at the −333.20 and −26.80 lines are dropped by the clearance.

Rows:
- Three ends a, b, c with a–b and b–c within the threshold and a–c not: the cell above, {26.80, 28.38, 29.84}. Two lines, at a (26.80) and c (29.84). b's rim (10v5) keeps b.
- The same with the rims visited in reverse (LANE_REV): the vertex numbering differs (index hash 5b68… against eb02…). The canonical mesh (sorted triangles of position bits, a new hash) is identical, 1820a6f1114a269a in both orders. So the geometry is order-free. The point ids are not, and they never were.
- Two ends either side of the wrap (one-rim cell c = cos 45°, ends at 45° and 315°, threshold forced to 1.6 rad): one cluster starting after the widest gap (45°→315°), members {315°, 405°}. The line stands at 315°, the first met.
  - This cell then refuses FoldedTriangle on 5v1 at δ 1e9 and 1, because 1.6 rad drops nearly every division point.
  - Main meshes it. It is an artefact of the forced threshold, not of the clause; I could find no gentler body with two ends near the wrap.
- A division point within the threshold of a cluster's last member and beyond its first (threshold forced to 0.3 rad, part 1 = the same): cluster {26.80, 28.38, 29.84}. The division point at 45° is 0.265 rad from 29.84 and 0.318 from 26.80: NOT laid (dropped = 8 in the cell, 45° and 315° among them). It meshes, 128 triangles.

(3) A physical body with this topology: not built. I tried the one-rim, two-ends (turned about z) and quarter-arc bodies. Every face there owns one end of the pair, or the turn destroys the v-rims. Owed by the unit.

The 2808 against 2880 trace: one body done, r 0.1 c 0.54 δ 1e9. The run-wide probe and State 3 give IDENTICAL bytes there (112 triangles, hash ddddbd44…). The earlier 120 came from my t5 "run" set, which ran WITHOUT LANE_CLEAR_DIV. So the difference was the clearance box (the division step), not the rule. Measured on this one body; the other runs are inferred to be the same.

The State 3 ci set and pole map (the old clause) finished; I am reading them, then re-running under the corrected clause in your order: the controls (bytes against the earlier State 3), the regression sweep, the tangent mesh runs, the notched pipe, ci and the pole map.

### The earlier clause: ci set, pole map, tangent cell (00:54Z)

Results under the OLD-clause State 3 (K 1024, chained per-face clusters, run before the correction). Measured.
- ci set (mesh, profile ci): 418 pass and 6 fail out of 424, the same 6 reds as the run-wide probe (the moved pins: pi6 cone, route_rows k_stream, wrap-tip, the eps inventory, patch_memo, the δ row).
- Pole map: 39 cells mesh and 9 refuse FoldedTriangle. The 9 are exactly the cells main pins as refusing: 1e-7 from the pole × δ {0.05, 0.02, 0.005} × {a ∪ b, b ∪ a, a ∖ b}. No other cell changes outcome. Rounds: not yet compared with main.
- Tangent cell, State 2 (1/16, K 1024): all 21 built cells mesh, no round, nothing under 1e3 × the bound.
  - The rim piece is 0.97 of a step at α 0.01 (the division point dropped).
  - At α 1e-6 and 1e-7 there is no short piece, except 1e-3 of a gap, where the piece is 0.999 of a step.
- Tangent cell, State 3 K 16: all built cells mesh, no round.
  - α 0.01: at gaps 3–3000 A the division point is dropped (nothing under 1e3); at g 1e-5 and 1e-3 it is laid, with pieces 1.27e-5 and 1.27e-3 steps and nothing under 1e3.
  - α 1e-6: a piece of 1.273e-6 steps at every gap of 3–3000 A, least dot 279 × the bound. This is the rim's own two ends, 2α apart, not the division point.
  - α 1e-7: the ends fall within the fraction and merge (nothing small).
- State 3 K 1024 and today's arm on the tangent cell: still running.
- Your reopen test (ii), the tangent cell failing above the fraction at an angle a body can have: NONE SEEN. The boolean builds α 1e-2, 1e-6 and 1e-7 and refuses 1e-4 (the belly-graze escalation); the least dot at a laid piece is 279.

Now running under the CORRECTED clause (State 3 K 1024, LANE_R2C): the 100 controls (bytes against the old State 3 run), the regression sweep (r 0.1 at δ 1e9, 1, 0.1; ×100, r 0.05 and r 0.001 at δ 1e9; g 1e-16 to π/40 m, both sides; main beside), the notched pipe (both rows, against main), the ci set and the pole map.

### The corrected clause: ci set and pole map (00:56Z)

CORRECTED CLAUSE (State 3 K 1024, LANE_R2C, anchored run-level clusters): ci set and pole map. Measured.

ci set (mesh, profile ci, removal off):
- 418 pass and 6 fail out of 424, the same 6 reds as the run-wide probe and the old-clause State 3.
- Against the old-clause State 3: 0 face rows change outcome or rounds, and the triangles are equal (299956 against 299956).
- Against today's main: 4 face rows differ in rounds or outcome.
  - pi6 cone and patch_memo are the known moved pins and the probe artefact.
  - m5_pr11_trimmed::a_wide_tilted_cylinder_meshes_at_every_delta 3v1: main takes correction rounds there (1 round at one δ, 3 at another); the arm takes NONE at every δ, with slightly more triangles. This is the wide tilted cylinder item: the arm removes its correction rounds.
- Triangles against main: 298272 → 299956, +0.56%.
- Rim pieces under 1/16 of a step: 61 of 1,993 rim-calls (it was 63). The SHORTEST is now 8.89e-4 of a step (it was 1.59e-11 before the rule), above 2^-20 (9.5e-7). Widest rim piece 1.000 step; widest lattice gap 1.000 step.
- Division points dropped beside an undroppable line: 7, in a_hole_in_a_concave_arcs_lens_refuses (×3), patch_memo (×2) and a_pipe_notched_on_its_seam (×2).
- Clusters with more than one member: 1,069 logged. The widest is 2.8e-16 rad, so every cluster on ci is a pair of ends one or two ulps apart; nothing wider merges.
- laid_once 21; end_served 0, since the rule now serves those as merged lines.
- Your reopen test (i), a piece between 2^-20 and 1/16 of a step costing a correction round or changing an outcome under State 3 on ci: NONE SEEN. Rounds are unchanged from the old clause, and the only change against main is the wide tilted cylinder losing its rounds.

Pole map: identical to the old-clause State 3. 39 mesh; the 9 that refuse are exactly main's pinned FoldedTriangle cells (1e-7 × δ {0.05, 0.02, 0.005} × 3 ops). Rounds against main: not yet compared.

Still running: the 100 controls (bytes against the old State 3), the regression sweep, the notched pipe (two rows, against main), and the tangent cell's State 3 K 1024 runs.

Pole map under the corrected clause against today's main, measured: all 96 face rows are identical in fold rounds, correction rounds and outcome (0 differences). The 9 pinned refusals are unchanged.

### The refusing cell, the regression sweep, the notched pipe, the controls (00:58Z)

REOPEN TRIGGER (i) FIRED: a piece between 2^-20 and 1/16 of a step changes an outcome under State 3. Measured.

Cell: one-rim torus, tube r 0.001 (ring 1), LANE_YLO −2, with the section end 1e-2 rad (0.573°) inside the 45° division point. The rim piece is 1.273e-2 of a step (DIV2RIM, rims 5v3 and 6v3): above 2^-20 and below 1/16 = 6.25e-2.
| state | δ 1e9 | δ 1 | δ 0.1 |
|---|---|---|---|
| main | meshes (108) | meshes (108) | meshes (140) |
| State 2 (1/16, K 1024) | meshes (108) | meshes (108) | meshes (156) |
| State 3 K 1024, corrected clause | FoldedTriangle on 8v1, after 32 fold rounds | FoldedTriangle | meshes (156) |
| State 3 K 1024, old clause | FoldedTriangle | FoldedTriangle | meshes (156) |
| today's arm (run-wide) | FoldedTriangle | FoldedTriangle | meshes (156) |
- The neighbour cell (c 0.7000004167) meshes in every state.
- At tube 0.1, 0.05 and ×100 the same gap meshes, with nothing under 1e3 × the bound. Only tube 0.001 refuses. I have not swept tube 0.01 at this gap.

The first-attempt folds on 8v1 (4 mirror triangles). One is:
- B17 (−315.532°, 45°): a chord point of the section edge 13v1;
- N10 (−270°, 45°): a lattice node;
- B32 (−315°, 90°): the division point on rim 5v3. The rim's end B1 is at −315.573°, 1e-2 rad from it.

Its numbers: |n| = 2.26e-3, bound 1.38e-15; dot −1.44e-3 at B17 and N10, −2.25e-3 at B32. So this is a GENUINE reversed triangle, not a rounding one, wound against the face by about 40% of |n|.

Inferred: on the thin tube the chart is very anisotropic (a 45° column step on the ring against a 1 mm tube). The node 45° away in u, the section point and the division point beside the end form a triangle across the tube's top that turns past square. The centre cure does not converge (32 rounds).
- Main has no division point there; its rim chords come from the chord pass, so it never makes this triangle.
- State 2 drops the division point (within 1/16 of the step), and the end serves.

So the sixteenth does something the fraction does not, on a real body (thin tube 0.001, end 0.57° off a division point).

The rest of the regression sweep under the corrected clause:
- r 0.1 at δ 1e9, 1 and 0.1; ×100, r 0.05 and r 0.001 at δ 1e9; g from 1e-16 m up to 7.85e-2 m, both sides: every other cell meshes.
- No cell other than this one has a triangle under 1e3 × the bound, and none takes a round.
- Main meshes every cell of the r 0.1 sweep.

Notched pipe: both rows (a_pipe_notched_on_its_seam_meshes_at_every_delta, which runs δ 5e-3, 1e-3 and 2e-4, and a_notched_or_holed_pipe_wall_meshes) PASS under the corrected clause and on main. The seam row drops 1 division point per run.

Controls under the corrected clause: all 100 mesh with no round. 55 runs have a different index hash from the old-clause State 3 at equal triangle counts. I am re-running the old clause with the canonical (order-free) hash to tell renumbering from geometry.
