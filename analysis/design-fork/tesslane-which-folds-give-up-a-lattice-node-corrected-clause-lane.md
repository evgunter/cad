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
