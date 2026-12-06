RECTANGLE-MEASURE follow-up 3, probes 1, 2 and 4: branch @ 53d2a226ca, write-up in thin-torus.md. Everything here is measured on a debug build. Probe 3 is the addendum's thin torus, already reported.

1. **Tiers.**
   - Extreme torus: tiers 1–3 ok; built with the public revolve.
   - Short cone band of split_rulings (`turned` = public revolve of R 200, h 5e-5, half-angle 1°):
     - Tiers 1–3 ok and the finish ok, so it is valid at rest.
     - Lattice arm: refuses SphereTrimShape DevelopedMerge at δ 10 and δ 1.
     - Curved lane and the walk arm: meshes, with 72 and 220 triangles.
   - The same band with its seam split at 0.5 and placed (the test's `split`):
     - Tier 3 and the finish refuse JoinableVertexAtRest{8v3}.
     - Meshes on both lanes, with 74 and 222 triangles.
2. **quadric_pair_sections::a_loops_edges… — correction.**
   - The test never calls tessellate: it is topo::intersect, finished and transform_rigid only.
   - It aborts on allocation under my `ulimit -v 6000000` at the default ε with no switch on. The no-switch shadow runs m2 and m5 abort at about 60 s.
   - It passes at 1e-6 and at 1e-12 under the same cap, and it passes with no cap.
   - So the abort comes from my cap, not from any face's lattice. I retract my earlier attribution to the switch.
   - No lattice over 1e5 nodes is laid, and tessellate is never entered.
3. **(Probe 3)** See the addendum report: the flat-centroid fold read, not 3 rows against 4.
4. **join::tests::every_lane_reads_the_pieces_of_its_split** (torus face, δ 0.02).
   - Boundary is the same on both lanes: 100 points.
   - Lattice is the same: 96 interior points. Curved: nu 49 × nv 3. Chart: 49 columns × 2 rows.
   - Neither lane adds correction or fold points.
   - The difference is the join. It splits 4 sides of the chart-lane patch against 2 of the curved lane's (JOIN-SPLIT dump). That gives 2 more points and the +4 triangles.
   - Why the census finds 2 more unshared sides against the CDT's diagonals is not traced.

Nothing is left running.
