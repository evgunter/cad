(lattice-node-out) Fork 12 run: the plan, before building.

A warning first: my quick M-h (columns = rim points, on every analytic arm, no guards) turned 42 of 424 ci rows red, with removal on and off alike. They are mostly ball/pole and digest rows: pole fans, the one-face ball, placed balls, a cone through its apex, the funnel, plus every byte or digest pin. So the general version needs the guards below, and I will report what each guard leaves out.

(i) Columns. On every analytic lattice face (torus, cylinder, cone, sphere; the walked cylinder/cone faces take no lattice and are untouched):
- The face's rim points are its polygon points on a lifted row whose pcurve is a coordinate line holding v (`straight_row` == Some(false)), excluding singular points (a pole, an apex).
- The columns are those points' u, strictly inside (u0, u1), deduplicated bitwise. They are continued at the face's own column step hu = (u1 − u0)/nu past the outermost rim point toward u0 and toward u1, stopping half a step short of the window's end.
- A face with no such rim point keeps its lattice as built.
- Cannot reach: a rim that is not a coordinate line (a tilted or spiric section is not a rim here); a spline face; and I leave `repeat_columns`' #678 guard as it is: a face whose polygon holds one id at two u keeps its original columns, and I count those faces.

(ii) The cut, in `tessellate` right after `compute_chords`, where the band is known. For each analytic face, take its lift's rim rows (coordinate lines holding v). For each pair of its rims whose v differ, read the chord points' chart u (the pcurve at the chord parameters, as the polygon reads them) and insert into each rim the other rims' u. The edge parameter t is found by bisection on the rim's monotone u(t); for a periodic chart, u is matched modulo the period.
- "Reuse the other rim's parameter exactly": two edges have different parameters in general. Where two rims' pcurves give the same u at the same t (one parameterisation), I reuse t bitwise; otherwise I bisect, and I count which.
- Never add where the rim already has that parameter (bitwise) or a vertex at that u (bitwise).
- New points are minted on the edge's carrier and go into `ChordPass`, so both faces of the edge read them. Repeat over all faces until no rim gains a point, capped at 8 passes.
- Cannot reach: rims of a spline chart; a rim whose u(t) is not monotone (I check, and skip and count).
- On (6): I will report pairs equal to 1e-9 but not bitwise, and whether they share end vertices and a schedule count.

Time: about an hour to build both and check them on the controls, then about 30 minutes of runs (ci set and pole map with removal off, plus the controls). I will send (1), (5) and (6) first, as soon as the cut runs, since they need no meshing comparison. Each hack is committed to the probe branch as it lands.
